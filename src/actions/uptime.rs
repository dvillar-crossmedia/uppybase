use std::collections::HashMap;

use laravel::db;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::time::ToSpan;
use serde::{Deserialize, Serialize};

const DAY: i64 = 24 * 60 * 60;

/// One slice of a monitor's history, aligned to the clock so polling never shifts the bars.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Bucket {
    /// Unix seconds at which the bucket starts.
    pub starts_at: i64,
    pub checks: i64,
    pub failures: i64,
    pub avg_response_ms: Option<i64>,
    pub min_response_ms: Option<i64>,
    pub max_response_ms: Option<i64>,
}

#[derive(db::FromRow)]
struct BucketRow {
    monitor_id: Uuid,
    bucket: i64,
    checks: i64,
    failures: i64,
    avg_ms: Option<f64>,
    min_ms: Option<i64>,
    max_ms: Option<i64>,
}

/// The last `count` buckets of `bucket_seconds` each, for every given monitor.
pub async fn history(
    monitor_ids: &[Uuid],
    bucket_seconds: i64,
    count: i64,
) -> laravel::Result<HashMap<Uuid, Vec<Bucket>>> {
    let newest = laravel::now().timestamp().as_second().div_euclid(bucket_seconds);
    let oldest = newest - count + 1;
    let since = Timestamp::from_second(oldest * bucket_seconds)?;

    if monitor_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let rows = db::query!(
        "SELECT monitor_id,
                floor(extract(epoch from checked_at) / {bucket_seconds})::bigint AS bucket,
                count(*) AS checks,
                count(*) FILTER (WHERE NOT up) AS failures,
                avg(response_time_ms)::float8 AS avg_ms,
                min(response_time_ms)::bigint AS min_ms,
                max(response_time_ms)::bigint AS max_ms
         FROM check_results
         WHERE checked_at >= {since} AND monitor_id IN ({...monitor_ids})
         GROUP BY 1, 2"
    )
    .select_as::<BucketRow>()
    .await?;

    Ok(into_history(monitor_ids, rows, oldest, count, bucket_seconds))
}

/// The last `days` UTC days for every given monitor. Finished days come from their rollups, which outlive
/// pruned raw results; today is still filling up, so it is aggregated from raw results like `history` does.
pub async fn daily_history(monitor_ids: &[Uuid], days: i64) -> laravel::Result<HashMap<Uuid, Vec<Bucket>>> {
    let now = laravel::now();
    let today = now.timestamp().as_second().div_euclid(DAY);
    let oldest = today - days + 1;
    let today_starts_at = Timestamp::from_second(today * DAY)?;
    let today_date = now.date();
    let first_day = today_date.checked_sub((days - 1).days())?;

    if monitor_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let rows = db::query!(
        "SELECT monitor_id,
                (day - DATE '1970-01-01')::bigint AS bucket,
                checks,
                failures,
                response_sum_ms::float8 / nullif(response_count, 0) AS avg_ms,
                min_response_ms::bigint AS min_ms,
                max_response_ms::bigint AS max_ms
         FROM check_rollups
         WHERE monitor_id IN ({...monitor_ids}) AND day >= {first_day} AND day < {today_date}
         UNION ALL
         SELECT monitor_id,
                floor(extract(epoch from checked_at) / {DAY})::bigint AS bucket,
                count(*) AS checks,
                count(*) FILTER (WHERE NOT up) AS failures,
                avg(response_time_ms)::float8 AS avg_ms,
                min(response_time_ms)::bigint AS min_ms,
                max(response_time_ms)::bigint AS max_ms
         FROM check_results
         WHERE checked_at >= {today_starts_at} AND monitor_id IN ({...monitor_ids})
         GROUP BY 1, 2"
    )
    .select_as::<BucketRow>()
    .await?;

    Ok(into_history(monitor_ids, rows, oldest, days, DAY))
}

/// What a run of buckets adds up to.
pub struct Totals {
    pub checks: i64,
    pub failures: i64,
    /// The share of checks that passed, from 0 to 1, or `None` without checks.
    pub uptime: Option<f64>,
    /// The average response time of the passing checks.
    pub avg_response_ms: Option<i64>,
}

pub fn totals(buckets: &[Bucket]) -> Totals {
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

    Totals {
        checks,
        failures,
        uptime: (checks > 0).then(|| (checks - failures) as f64 / checks as f64),
        avg_response_ms: (timed_checks > 0).then(|| total_ms / timed_checks),
    }
}

fn into_history(
    monitor_ids: &[Uuid],
    rows: Vec<BucketRow>,
    oldest: i64,
    count: i64,
    bucket_seconds: i64,
) -> HashMap<Uuid, Vec<Bucket>> {
    let mut history: HashMap<Uuid, Vec<Bucket>> = monitor_ids
        .iter()
        .map(|id| (*id, empty(oldest, count, bucket_seconds)))
        .collect();

    for row in rows {
        let slot = usize::try_from(row.bucket - oldest).ok();

        if let Some(bucket) = history
            .get_mut(&row.monitor_id)
            .and_then(|buckets| buckets.get_mut(slot?))
        {
            bucket.checks = row.checks;
            bucket.failures = row.failures;
            bucket.avg_response_ms = row.avg_ms.map(|ms| ms.round() as i64);
            bucket.min_response_ms = row.min_ms;
            bucket.max_response_ms = row.max_ms;
        }
    }

    history
}

fn empty(oldest: i64, count: i64, bucket_seconds: i64) -> Vec<Bucket> {
    (oldest..oldest + count)
        .map(|index| Bucket {
            starts_at: index * bucket_seconds,
            checks: 0,
            failures: 0,
            avg_response_ms: None,
            min_response_ms: None,
            max_response_ms: None,
        })
        .collect()
}
