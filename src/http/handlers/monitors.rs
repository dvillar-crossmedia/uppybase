use laravel::inertia::{self, Page, props};
use laravel::time::Timestamp;
use serde::Serialize;

use crate::actions::uptime::{self, Bucket};
use crate::models::{Monitor, MonitorStatus};

const BUCKET_SECONDS: i64 = 30 * 60;
const BUCKETS: i64 = 48;

#[derive(Serialize)]
struct MonitorSummary {
    id: i64,
    name: String,
    kind: &'static str,
    target: Option<String>,
    status: MonitorStatus,
    paused: bool,
    last_checked_at: Option<Timestamp>,
    uptime: Option<f64>,
    avg_response_ms: Option<i64>,
    buckets: Vec<Bucket>,
}

#[laravel::auth::page(home)]
pub async fn index() -> laravel::Result<Page> {
    let monitors = Monitor::query()
        .order_by(Monitor::name.asc())
        .order_by(Monitor::id.asc())
        .get()
        .await?;
    let ids: Vec<i64> = monitors.iter().map(|monitor| monitor.id).collect();
    let mut history = uptime::history(&ids, BUCKET_SECONDS, BUCKETS).await?;

    let monitors: Vec<MonitorSummary> = monitors
        .into_iter()
        .map(|monitor| summarize(&monitor, history.remove(&monitor.id).unwrap_or_default()))
        .collect();

    Ok(inertia::render("monitors/Index", props! { monitors }))
}

fn summarize(monitor: &Monitor, buckets: Vec<Bucket>) -> MonitorSummary {
    let checks: i64 = buckets.iter().map(|bucket| bucket.checks).sum();
    let failures: i64 = buckets.iter().map(|bucket| bucket.failures).sum();

    let timed: Vec<&Bucket> = buckets
        .iter()
        .filter(|bucket| bucket.avg_response_ms.is_some())
        .collect();
    let timed_checks: i64 = timed.iter().map(|bucket| bucket.checks - bucket.failures).sum();
    let total_ms: i64 = timed
        .iter()
        .map(|bucket| bucket.avg_response_ms.unwrap_or(0) * (bucket.checks - bucket.failures))
        .sum();

    MonitorSummary {
        id: monitor.id,
        name: monitor.name.clone(),
        kind: monitor.probe.kind(),
        target: monitor.probe.target(),
        status: monitor.status,
        paused: monitor.paused,
        last_checked_at: monitor.last_checked_at,
        uptime: (checks > 0).then(|| (checks - failures) as f64 / checks as f64),
        avg_response_ms: (timed_checks > 0).then(|| total_ms / timed_checks),
        buckets,
    }
}
