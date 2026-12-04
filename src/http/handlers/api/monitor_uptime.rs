use laravel::prelude::*;
use laravel::str::Uuid;
use serde::Serialize;

use crate::actions::uptime::{self, Bucket};
use crate::http::handlers::monitors::Range;
use crate::models::Monitor;

#[laravel::query]
pub struct UptimeQuery {
    #[default]
    range: Range,
}

/// The same figures as the monitor's page in the dashboard, for one of its ranges.
#[derive(Serialize)]
pub struct UptimeResource {
    monitor_id: Uuid,
    range: Range,
    bucket_seconds: i64,
    checks: i64,
    failures: i64,
    uptime: Option<f64>,
    avg_response_ms: Option<i64>,
    buckets: Vec<Bucket>,
}

pub async fn show(monitor: Monitor, Query(query): Query<UptimeQuery>) -> laravel::Result<Json<UptimeResource>> {
    let (bucket_seconds, count) = query.range.buckets();

    let buckets = uptime::history(&[monitor.id], bucket_seconds, count)
        .await?
        .remove(&monitor.id)
        .unwrap_or_default();
    let totals = uptime::totals(&buckets);
    let down_seconds = uptime::downtime_of(&monitor, &buckets).await?;

    Ok(Json(UptimeResource {
        monitor_id: monitor.id,
        range: query.range,
        bucket_seconds,
        checks: totals.checks,
        failures: totals.failures,
        uptime: uptime::share(&monitor, &buckets, down_seconds),
        avg_response_ms: totals.avg_response_ms,
        buckets,
    }))
}
