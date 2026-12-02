use laravel::db::seeder;
use laravel::model::{create, row};
use laravel::prelude::*;

use crate::actions::rollups;
use crate::models::{
    CheckResult, DnsRecordType, Incident, Monitor, MonitorEnvironment, MonitorGroup, MonitorStatus, Probe, StatusPage,
    User,
};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    Ok(())
}

const HISTORY_DAYS: i64 = 30;

/// Monitors with a month of history that the engine keeps checking from then on: `laravel db:seed demo`.
#[seeder(without_events)]
pub async fn demo() -> laravel::Result<()> {
    let http = |url: &str| Probe::Http {
        url: url.into(),
        expected_status: None,
        keyword: None,
        json: None,
    };

    // Every target is real, so live checks carry the seeded history on; `.invalid` never resolves and keeps
    // the Checkout outage going.
    let storefront = create!(MonitorGroup { name: "Storefront" }).await?;
    let platform = create!(MonitorGroup { name: "Platform" }).await?;
    let production = create!(MonitorEnvironment { name: "Production" }).await?;
    let staging = create!(MonitorEnvironment { name: "Staging" }).await?;

    let monitors = [
        ("Marketing site", http("https://example.com"), 180, Outage::None),
        ("API", http("https://example.org"), 90, Outage::Between(840, 815)),
        (
            "Postgres",
            Probe::Tcp {
                host: "127.0.0.1".into(),
                port: 5432,
            },
            4,
            Outage::None,
        ),
        (
            "DNS",
            Probe::Dns {
                hostname: "example.com".into(),
                record_type: DnsRecordType::A,
                expected: None,
            },
            22,
            Outage::Flaky,
        ),
        (
            "Certificate",
            Probe::Certificate {
                host: "example.com".into(),
                port: 443,
                min_days_remaining: 14,
            },
            140,
            Outage::None,
        ),
        (
            "Checkout",
            http("https://checkout.example.invalid"),
            320,
            Outage::Between(95, 0),
        ),
    ];

    let page = create!(StatusPage::factory() {
        name: "Example status",
        slug: "demo",
        description: "Live status of the example services.",
    })
    .await?;

    for (seed, (name, probe, base_ms, outage)) in (0..).zip(monitors) {
        let group = match name {
            "Marketing site" | "Certificate" | "Checkout" => &storefront,
            _ => &platform,
        };
        let status = if outage.is_down(0) {
            MonitorStatus::Down
        } else {
            MonitorStatus::Up
        };
        let monitor = create!(Monitor::factory() {
            name,
            probe,
            status,
            last_checked_at: laravel::now(),
            group_id: Some(group.id),
            environment_id: Some(production.id),
        })
        .await?;

        seed_history(&monitor, seed, base_ms, outage).await?;
        seed_incident(&monitor, outage).await?;
        page.monitors().attach(&monitor).await?;
    }

    create!(Monitor::factory().push() {
        name: "Nightly backup",
        next_check_at: never(),
        environment_id: Some(production.id),
    })
    .await?;
    create!(Monitor::factory().paused() {
        name: "Staging",
        group_id: Some(storefront.id),
        environment_id: Some(staging.id),
    })
    .await?;

    // The history went in bulk, past the per-check rollup, so status pages need it rolled up.
    rollups::rebuild(laravel::now().minus(HISTORY_DAYS.days()).date()).await?;

    Ok(())
}

// No heartbeat ever arrives for the demo push monitor, so its deadline sits far enough out to keep it waiting...
fn never() -> laravel::time::ZonedDateTime {
    laravel::now().plus(10.years())
}

#[derive(Clone, Copy)]
enum Outage {
    None,
    /// Down from the first to the second number of minutes ago.
    Between(i64, i64),
    Flaky,
}

impl Outage {
    fn is_down(self, minutes_ago: i64) -> bool {
        match self {
            Outage::None => false,
            Outage::Between(from, until) => (until..=from).contains(&minutes_ago),
            Outage::Flaky => minutes_ago % 97 == 13,
        }
    }
}

async fn seed_incident(monitor: &Monitor, outage: Outage) -> laravel::Result<()> {
    let Outage::Between(from, until) = outage else {
        return Ok(());
    };

    let now = laravel::now();
    let resolved_at = (until > 0).then(|| now.minus(until.minutes()));

    create!(Incident {
        monitor,
        cause: "Connection timed out",
        started_at: now.minus(from.minutes()),
        resolved_at,
    })
    .await?;

    Ok(())
}

async fn seed_history(monitor: &Monitor, seed: i64, base_ms: i32, outage: Outage) -> laravel::Result<()> {
    let now = laravel::now();
    let minutes: Vec<i64> = (0..HISTORY_DAYS * 24 * 60).step_by(5).collect();

    for chunk in minutes.chunks(500) {
        let rows = chunk.iter().map(|&minutes_ago| {
            let up = !outage.is_down(minutes_ago);
            let jitter = ((minutes_ago * 7919 + seed * 31) % 40) as i32;

            row!(CheckResult {
                monitor_id: monitor.id,
                up,
                response_time_ms: up.then_some(base_ms + jitter),
                message: (!up).then(|| "Connection timed out".to_string()),
                checked_at: now.minus(minutes_ago.minutes()),
            })
        });

        CheckResult::insert(rows).await?;
    }

    Ok(())
}
