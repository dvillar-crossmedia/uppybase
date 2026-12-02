use laravel::model::{create, update};
use laravel::prelude::*;

use crate::actions::probes::Outcome;
use crate::jobs::CheckMonitor;
use crate::models::{CheckResult, Monitor, MonitorStatus};

pub async fn dispatch_due() -> laravel::Result<()> {
    let due = Monitor::query()
        .filter(Monitor::paused.eq(false) & Monitor::next_check_at.le(laravel::now().timestamp()))
        .get()
        .await?;

    for monitor in due {
        if claim(&monitor).await? {
            CheckMonitor { monitor_id: monitor.id }.dispatch().await?;
        }
    }

    Ok(())
}

pub async fn record(mut monitor: Monitor, outcome: Outcome) -> laravel::Result<Monitor> {
    let now = laravel::now();

    create!(CheckResult {
        monitor: &monitor,
        up: outcome.up,
        response_time_ms: outcome.response_time_ms,
        message: outcome.message,
        checked_at: now.clone(),
    })
    .await?;

    let failures = if outcome.up {
        0
    } else {
        monitor.consecutive_failures + 1
    };
    let status = if outcome.up {
        MonitorStatus::Up
    } else if failures > monitor.retries {
        MonitorStatus::Down
    } else {
        monitor.status
    };

    let has_changed = status != monitor.status;

    let mut update = monitor
        .update()
        .consecutive_failures(failures)
        .last_checked_at(now.clone())
        .status(status);

    if has_changed {
        update = update.status_changed_at(now);
    }

    update.await?;

    Ok(monitor)
}

pub async fn record_heartbeat(mut monitor: Monitor) -> laravel::Result<Monitor> {
    let grace = (monitor.interval_seconds + monitor.timeout_seconds).seconds();
    update!(monitor {
        next_check_at: laravel::now().plus(grace)
    })
    .await?;

    record(monitor, Outcome::up(None, None)).await
}

// Only the runner whose update still matches the loaded deadline may dispatch, so concurrent schedulers never double-check a monitor...
async fn claim(monitor: &Monitor) -> laravel::Result<bool> {
    let claimed = update!(Monitor::query().filter(
        Monitor::id.eq(monitor.id) & Monitor::next_check_at.eq(monitor.next_check_at)
    ) {
        next_check_at: laravel::now().plus(monitor.interval_seconds.seconds()),
    })
    .await?;

    Ok(claimed == 1)
}
