use laravel::db;
use laravel::str::Uuid;
use laravel::time::civil::Date;

use crate::actions::probes::Outcome;

/// Folds one check into its monitor's rollup for the UTC day it was recorded on.
/// Concurrent checks of a monitor queue on the rollup row's lock, so every increment lands.
pub async fn add(monitor_id: Uuid, day: Date, outcome: &Outcome) -> laravel::Result<()> {
    let failures = i64::from(!outcome.up);
    let measured = i64::from(outcome.response_time_ms.is_some());
    let response_ms = outcome.response_time_ms;
    let sum_ms = i64::from(response_ms.unwrap_or(0));

    db::query!(
        "INSERT INTO check_rollups
             (monitor_id, day, checks, failures, response_count, response_sum_ms, min_response_ms, max_response_ms)
         VALUES ({monitor_id}, {day}, 1, {failures}, {measured}, {sum_ms}, {response_ms}, {response_ms})
         ON CONFLICT (monitor_id, day) DO UPDATE SET
             checks = check_rollups.checks + 1,
             failures = check_rollups.failures + excluded.failures,
             response_count = check_rollups.response_count + excluded.response_count,
             response_sum_ms = check_rollups.response_sum_ms + excluded.response_sum_ms,
             min_response_ms = least(check_rollups.min_response_ms, excluded.min_response_ms),
             max_response_ms = greatest(check_rollups.max_response_ms, excluded.max_response_ms)"
    )
    .insert()
    .await?;

    Ok(())
}

/// Recomputes the rollups of `from` and every later day out of the raw results, returning how many it wrote.
/// Those days must still have all their raw results, so never pass a day that pruning may have reached.
pub async fn rebuild(from: Date) -> laravel::Result<u64> {
    db::transaction(async |_| {
        // Waiting out in-flight checks makes the snapshot include every result whose increment already landed,
        // while checks that start meanwhile block until the rebuilt row is committed and then add on top of it.
        db::query!("LOCK TABLE check_rollups IN EXCLUSIVE MODE")
            .statement()
            .await?;

        let rebuilt = db::query!(
            "INSERT INTO check_rollups
                 (monitor_id, day, checks, failures, response_count, response_sum_ms, min_response_ms, max_response_ms)
             SELECT monitor_id,
                    checked_at::date,
                    count(*),
                    count(*) FILTER (WHERE NOT up),
                    count(response_time_ms),
                    coalesce(sum(response_time_ms), 0),
                    min(response_time_ms),
                    max(response_time_ms)
             FROM check_results
             WHERE checked_at >= {from}
             GROUP BY 1, 2
             ON CONFLICT (monitor_id, day) DO UPDATE SET
                 checks = excluded.checks,
                 failures = excluded.failures,
                 response_count = excluded.response_count,
                 response_sum_ms = excluded.response_sum_ms,
                 min_response_ms = excluded.min_response_ms,
                 max_response_ms = excluded.max_response_ms"
        )
        .insert()
        .await?;

        Ok(rebuilt.rows_affected())
    })
    .await
}
