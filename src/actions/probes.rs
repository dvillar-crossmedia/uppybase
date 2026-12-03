use std::sync::Arc;
use std::time::Instant;

use hickory_resolver::Resolver;
use hickory_resolver::proto::rr::RecordType;
use laravel::http::Method;
use laravel::http::client::reqwest::redirect::Policy;
use laravel::http::client::{PendingRequest, Response};
use laravel::task;
use laravel::time::Span;
use rustls::pki_types::ServerName;
use rustls::{ClientConfig, RootCertStore};
use serde_json::Value;
use tokio::net::{TcpStream, lookup_host};
use tokio_rustls::TlsConnector;

use crate::actions::domains;
use crate::models::{DnsRecordType, HttpAuth, HttpMethod, HttpProbe, Probe};

const SAVED_BODY_CHARS: usize = 4000;

pub struct Outcome {
    pub up: bool,
    pub response_time_ms: Option<i32>,
    pub message: Option<String>,
    /// What a failed HTTP check got back, kept so the failure can be read afterwards.
    pub response: Option<String>,
}

impl Outcome {
    pub fn up(response_time_ms: Option<i32>, message: Option<String>) -> Self {
        Self {
            up: true,
            response_time_ms,
            message,
            response: None,
        }
    }

    pub fn down(message: impl Into<String>) -> Self {
        Self {
            up: false,
            response_time_ms: None,
            message: Some(message.into()),
            response: None,
        }
    }

    /// The outcome for a monitor that expects its target to be unreachable.
    pub fn inverted(self) -> Self {
        if !self.up {
            return Self::up(None, self.message);
        }

        Self::down(match self.message {
            Some(message) => format!("Expected the check to fail, but it passed: {message}"),
            None => "Expected the check to fail, but it passed".into(),
        })
    }
}

struct Failure {
    message: String,
    response: Option<String>,
}

impl<T: Into<String>> From<T> for Failure {
    fn from(message: T) -> Self {
        Self {
            message: message.into(),
            response: None,
        }
    }
}

type Verdict = Result<Option<String>, Failure>;

pub async fn run(probe: &Probe, timeout: Span) -> Outcome {
    let started = Instant::now();

    let verdict = match task::timeout(timeout, attempt(probe)).await {
        Ok(verdict) => verdict,
        Err(_) => Err("Timed out".into()),
    };

    match verdict {
        Ok(message) => Outcome::up(i32::try_from(started.elapsed().as_millis()).ok(), message),
        Err(failure) => Outcome {
            response: failure.response,
            ..Outcome::down(failure.message)
        },
    }
}

async fn attempt(probe: &Probe) -> Verdict {
    match probe {
        Probe::Http(probe) => http(probe).await,
        Probe::Tcp { host, port } => tcp(host, *port).await,
        Probe::Ping { host } => ping(host).await,
        Probe::Dns {
            hostname,
            record_type,
            expected,
        } => dns(hostname, *record_type, expected.as_deref()).await,
        Probe::Certificate {
            host,
            port,
            min_days_remaining,
        } => certificate(host, *port, *min_days_remaining).await,
        Probe::Domain {
            domain,
            min_days_remaining,
        } => domain_registration(domain, *min_days_remaining).await,
        Probe::Push => Err("No heartbeat received".into()),
    }
}

async fn http(probe: &HttpProbe) -> Verdict {
    let response = request(probe).await.map_err(|error| error.to_string())?;

    match assert(probe, &response) {
        Ok(()) => Ok(Some(response.status().to_string())),
        Err(message) => Err(Failure {
            message,
            response: Some(snapshot(&response)),
        }),
    }
}

fn assert(probe: &HttpProbe, response: &Response) -> Result<(), String> {
    let status = response.status();

    if !probe.accepts(status.as_u16()) {
        return Err(format!("Unexpected status {status}"));
    }

    if let Some(keyword) = &probe.keyword {
        match (response.text().contains(keyword.as_str()), probe.keyword_absent) {
            (false, false) => return Err(format!("Keyword \"{keyword}\" not found")),
            (true, true) => return Err(format!("Keyword \"{keyword}\" found")),
            _ => {}
        }
    }

    if let Some(assertion) = &probe.json {
        let found = json_value(&response.text(), &assertion.path)?;

        if !assertion.holds(&found)? {
            return Err(format!(
                "Expected \"{}\" {} \"{}\", found \"{found}\"",
                assertion.path,
                assertion.operator.phrase(),
                assertion.value
            ));
        }
    }

    Ok(())
}

fn snapshot(response: &Response) -> String {
    let body = response.text();
    let mut saved: String = body.chars().take(SAVED_BODY_CHARS).collect();

    if saved.len() < body.len() {
        saved.push('…');
    }

    format!("HTTP {}\n\n{saved}", response.status()).trim_end().to_string()
}

fn request(probe: &HttpProbe) -> PendingRequest {
    let method = match probe.method {
        HttpMethod::Get => Method::GET,
        HttpMethod::Head => Method::HEAD,
        HttpMethod::Post => Method::POST,
        HttpMethod::Put => Method::PUT,
        HttpMethod::Patch => Method::PATCH,
        HttpMethod::Delete => Method::DELETE,
    };
    let mut request = PendingRequest::new().request(method, &probe.url);

    // The body goes first, so a Content-Type header of the monitor's own replaces the JSON default...
    if let Some(body) = &probe.body {
        request = request.body(body.clone(), "application/json");
    }

    request = match &probe.auth {
        Some(HttpAuth::Basic { username, password }) => {
            request.basic_auth(username, password.as_deref().unwrap_or_default())
        }
        Some(HttpAuth::Bearer { token }) => request.token(token.as_deref().unwrap_or_default()),
        None => request,
    };

    for header in &probe.headers {
        request = request.header(&header.name, header.value.as_deref().unwrap_or_default());
    }

    // A transport of its own costs a connection pool per check, so only probes that ask for one get it...
    if probe.ignore_tls_errors || probe.max_redirects.is_some() {
        let (ignore_tls_errors, max_redirects) = (probe.ignore_tls_errors, probe.max_redirects);

        request = request.configure_transport(move |transport| {
            let transport = transport.danger_accept_invalid_certs(ignore_tls_errors);

            match max_redirects {
                Some(limit) => transport.redirect(Policy::limited(limit.into())),
                None => transport,
            }
        });
    }

    request
}

fn json_value(body: &str, path: &str) -> Result<String, String> {
    let document: Value = serde_json::from_str(body).map_err(|_| "Response is not valid JSON".to_string())?;

    match document.pointer(&format!("/{}", path.replace('.', "/"))) {
        Some(Value::String(text)) => Ok(text.clone()),
        Some(value) => Ok(value.to_string()),
        None => Err(format!("JSON path \"{path}\" not found")),
    }
}

async fn tcp(host: &str, port: u16) -> Verdict {
    TcpStream::connect((host, port))
        .await
        .map_err(|error| error.to_string())?;

    Ok(None)
}

async fn ping(host: &str) -> Verdict {
    let address = lookup_host((host, 0))
        .await
        .map_err(|error| error.to_string())?
        .next()
        .ok_or("Host did not resolve")?
        .ip();

    surge_ping::ping(address, &[0; 8])
        .await
        .map_err(|error| error.to_string())?;

    Ok(Some(address.to_string()))
}

async fn dns(hostname: &str, record_type: DnsRecordType, expected: Option<&str>) -> Verdict {
    let record_type = match record_type {
        DnsRecordType::A => RecordType::A,
        DnsRecordType::Aaaa => RecordType::AAAA,
        DnsRecordType::Cname => RecordType::CNAME,
        DnsRecordType::Mx => RecordType::MX,
        DnsRecordType::Ns => RecordType::NS,
        DnsRecordType::Txt => RecordType::TXT,
    };

    // A fresh resolver per check keeps answers uncached, so record changes show up immediately...
    let resolver = Resolver::builder_tokio()
        .and_then(|builder| builder.build())
        .map_err(|error| error.to_string())?;

    let lookup = resolver
        .lookup(hostname, record_type)
        .await
        .map_err(|error| error.to_string())?;

    let records: Vec<String> = lookup
        .answers()
        .iter()
        .filter(|record| record.record_type() == record_type)
        .map(|record| record.data.to_string().trim_end_matches('.').to_string())
        .collect();

    if records.is_empty() {
        return Err(format!("No {record_type} records found").into());
    }

    let found = records.join(", ");

    if let Some(expected) = expected
        && !records.iter().any(|record| record == expected.trim_end_matches('.'))
    {
        return Err(format!("Expected {expected}, found {found}").into());
    }

    Ok(Some(found))
}

async fn certificate(host: &str, port: u16, min_days_remaining: i64) -> Verdict {
    let expires_at = certificate_expiry(host, port).await?;
    let days_remaining = (expires_at - laravel::now().timestamp().as_second()) / 86_400;

    if days_remaining < min_days_remaining {
        return Err(format!("Certificate expires in {days_remaining} days").into());
    }

    Ok(Some(format!("Certificate valid for {days_remaining} days")))
}

async fn domain_registration(domain: &str, min_days_remaining: i64) -> Verdict {
    let expires_at = domains::expiry(domain).await?;
    let days_remaining = (expires_at.as_second() - laravel::now().timestamp().as_second()).div_euclid(86_400);

    if days_remaining < 0 {
        return Err(format!("Domain expired {} days ago", -days_remaining).into());
    }

    if days_remaining < min_days_remaining {
        return Err(format!("Domain expires in {days_remaining} days").into());
    }

    Ok(Some(format!("Domain registered for {days_remaining} more days")))
}

async fn certificate_expiry(host: &str, port: u16) -> Result<i64, String> {
    let mut roots = RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());

    let config = ClientConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .with_safe_default_protocol_versions()
        .map_err(|error| error.to_string())?
        .with_root_certificates(roots)
        .with_no_client_auth();

    let server_name = ServerName::try_from(host.to_owned()).map_err(|error| error.to_string())?;
    let stream = TcpStream::connect((host, port))
        .await
        .map_err(|error| error.to_string())?;
    let stream = TlsConnector::from(Arc::new(config))
        .connect(server_name, stream)
        .await
        .map_err(|error| error.to_string())?;

    let (_, session) = stream.get_ref();
    let leaf = session
        .peer_certificates()
        .and_then(|chain| chain.first())
        .ok_or("No certificate presented")?;

    let (_, certificate) = x509_parser::parse_x509_certificate(leaf.as_ref()).map_err(|error| error.to_string())?;

    Ok(certificate.validity().not_after.timestamp())
}
