//! These probes cannot be faked, so they reach real hosts. Run them with `cargo test -- --ignored`.

use app::actions::probes::{self, Outcome};
use app::models::{DnsRecordType, Probe};
use laravel::testing::prelude::*;

async fn run(probe: Probe) -> Outcome {
    probes::run(&probe, 10.seconds()).await
}

#[laravel::test]
#[ignore = "requires network access"]
async fn pinging_a_reachable_host_succeeds(_app: Application) {
    let outcome = run(Probe::Ping {
        host: "127.0.0.1".into(),
    })
    .await;

    assert!(outcome.up, "{:?}", outcome.message);
}

#[laravel::test]
#[ignore = "requires network access"]
async fn pinging_an_unresolvable_host_fails(_app: Application) {
    assert!(
        !run(Probe::Ping {
            host: "does-not-exist.invalid".into()
        })
        .await
        .up
    );
}

#[laravel::test]
#[ignore = "requires network access"]
async fn existing_dns_records_are_found(_app: Application) {
    let outcome = run(Probe::Dns {
        hostname: "example.com".into(),
        record_type: DnsRecordType::Ns,
        expected: None,
    })
    .await;

    assert!(outcome.up, "{:?}", outcome.message);
}

#[laravel::test]
#[ignore = "requires network access"]
async fn an_unexpected_dns_record_fails(_app: Application) {
    let outcome = run(Probe::Dns {
        hostname: "example.com".into(),
        record_type: DnsRecordType::A,
        expected: Some("192.0.2.1".into()),
    })
    .await;

    assert!(!outcome.up);
    assert!(
        outcome
            .message
            .is_some_and(|message| message.starts_with("Expected 192.0.2.1"))
    );
}

#[laravel::test]
#[ignore = "requires network access"]
async fn a_missing_domain_fails_the_dns_probe(_app: Application) {
    let outcome = run(Probe::Dns {
        hostname: "does-not-exist.invalid".into(),
        record_type: DnsRecordType::A,
        expected: None,
    })
    .await;

    assert!(!outcome.up);
}

#[laravel::test]
#[ignore = "requires network access"]
async fn a_valid_certificate_passes(_app: Application) {
    let outcome = run(Probe::Certificate {
        host: "example.com".into(),
        port: 443,
        min_days_remaining: 1,
    })
    .await;

    assert!(outcome.up, "{:?}", outcome.message);
}

#[laravel::test]
#[ignore = "requires network access"]
async fn a_certificate_close_to_expiry_fails(_app: Application) {
    let outcome = run(Probe::Certificate {
        host: "example.com".into(),
        port: 443,
        min_days_remaining: 10_000,
    })
    .await;

    assert!(!outcome.up);
    assert!(
        outcome
            .message
            .is_some_and(|message| message.starts_with("Certificate expires in"))
    );
}

#[laravel::test]
#[ignore = "requires network access"]
async fn an_untrusted_certificate_fails(_app: Application) {
    let outcome = run(Probe::Certificate {
        host: "self-signed.badssl.com".into(),
        port: 443,
        min_days_remaining: 1,
    })
    .await;

    assert!(!outcome.up);
}

#[laravel::test]
#[ignore = "requires network access"]
async fn a_registered_domain_reports_its_expiry(_app: Application) {
    let outcome = run(Probe::Domain {
        domain: "example.com".into(),
        min_days_remaining: 1,
    })
    .await;

    assert!(outcome.up, "{:?}", outcome.message);
    assert!(
        outcome
            .message
            .is_some_and(|message| message.starts_with("Domain registered for"))
    );
}

#[laravel::test]
#[ignore = "requires network access"]
async fn registries_that_hide_or_lack_expiry_dates_say_so(_app: Application) {
    for (domain, expected) in [
        ("sidn.nl", "The .nl registry does not publish expiry dates"),
        (
            "denic.de",
            "The .de registry has no RDAP service, so its expiry dates cannot be looked up",
        ),
    ] {
        let outcome = run(Probe::Domain {
            domain: domain.into(),
            min_days_remaining: 1,
        })
        .await;

        assert!(!outcome.up);
        assert_eq!(outcome.message.as_deref(), Some(expected));
    }
}
