use std::collections::HashMap;

use laravel::cache;
use laravel::http::client;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Deserialize;

const REGISTRIES_URL: &str = "https://data.iana.org/rdap/dns.json";
const REGISTRIES_KEY: &str = "rdap-registries";

#[derive(Deserialize)]
struct Registries {
    /// Pairs of the TLDs a registry runs and the addresses of its RDAP service.
    services: Vec<(Vec<String>, Vec<String>)>,
}

#[derive(Deserialize)]
struct Registration {
    #[serde(default)]
    events: Vec<Event>,
}

#[derive(Deserialize)]
struct Event {
    #[serde(rename = "eventAction")]
    action: String,
    #[serde(rename = "eventDate")]
    date: String,
}

/// Whether the text reads as a domain name: dot-separated labels and nothing around them.
pub fn is_name(text: &str) -> bool {
    let labels: Vec<&str> = text.split('.').collect();
    let is_label = |label: &&str| {
        !label.is_empty()
            && label.len() <= 63
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    };

    text.len() <= 253 && labels.len() >= 2 && labels.iter().all(is_label)
}

/// When the domain's registration runs out, as its registry reports it over RDAP.
///
/// A registration changes a few times a year at most and registries limit how often they are
/// asked, so an answer is kept for hours however often the monitor checks.
pub async fn expiry(domain: &str) -> Result<Timestamp, String> {
    let domain = domain.trim().trim_end_matches('.').to_ascii_lowercase();
    let key = format!("domain-expiry:{domain}");

    if let Some(seconds) = cache::get::<i64>(&key).await.map_err(|error| error.to_string())? {
        return Timestamp::from_second(seconds).map_err(|error| error.to_string());
    }

    let expires_at = look_up(&domain).await?;
    cache::put(&key, expires_at.as_second(), 6.hours())
        .await
        .map_err(|error| error.to_string())?;

    Ok(expires_at)
}

async fn look_up(domain: &str) -> Result<Timestamp, String> {
    let tld = domain.rsplit('.').next().unwrap_or_default();
    let Some(registry) = registries().await?.remove(tld) else {
        return Err(format!(
            "The .{tld} registry has no RDAP service, so its expiry dates cannot be looked up"
        ));
    };

    let url = format!("{}/domain/{domain}", registry.trim_end_matches('/'));
    let response = client::get(&url)
        .accept("application/rdap+json")
        .await
        .map_err(|error| error.to_string())?;

    if response.status() == StatusCode::NOT_FOUND {
        return Err(format!(
            "{domain} is not registered at the .{tld} registry. Enter the registered domain, such as example.{tld}"
        ));
    }

    if !response.status().is_success() {
        return Err(format!("The .{tld} registry answered {}", response.status()));
    }

    let registration: Registration = serde_json::from_str(&response.text())
        .map_err(|_| format!("The .{tld} registry sent an answer that could not be read"))?;

    registration
        .events
        .iter()
        .find(|event| event.action == "expiration")
        .ok_or_else(|| format!("The .{tld} registry does not publish expiry dates"))?
        .date
        .parse()
        .map_err(|_| format!("The .{tld} registry sent an expiry date that could not be read"))
}

/// The RDAP service of every TLD that has one, from IANA's list.
async fn registries() -> Result<HashMap<String, String>, String> {
    if let Some(known) = cache::get(REGISTRIES_KEY).await.map_err(|error| error.to_string())? {
        return Ok(known);
    }

    let response = client::get(REGISTRIES_URL).await.map_err(|error| error.to_string())?;
    let listed: Registries = serde_json::from_str(&response.text())
        .ok()
        .filter(|_| response.status().is_success())
        .ok_or("The list of domain registries could not be loaded")?;

    let registries: HashMap<String, String> = listed
        .services
        .into_iter()
        .filter_map(|(tlds, urls)| Some((tlds, urls.into_iter().find(|url| url.starts_with("https://"))?)))
        .flat_map(|(tlds, url)| tlds.into_iter().map(move |tld| (tld.to_ascii_lowercase(), url.clone())))
        .collect();

    cache::put(REGISTRIES_KEY, &registries, 1.days())
        .await
        .map_err(|error| error.to_string())?;

    Ok(registries)
}
