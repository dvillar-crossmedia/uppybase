use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::actions::probes::Outcome;
use crate::actions::rollups;
use crate::events::MonitorStatusChanged;
use crate::jobs::CheckMonitor;
use crate::models::{CheckResult, Incident, Monitor, MonitorStatus};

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
    let previous = monitor.status;

    db::transaction(async |_| {
        create!(CheckResult {
            monitor: &monitor,
            up: outcome.up,
            response_time_ms: outcome.response_time_ms,
            message: outcome.message.clone(),
            checked_at: now.clone(),
        })
        .await?;

        rollups::add(monitor.id, now.date(), &outcome).await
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

    if let Some(incident) = track_incident(&monitor, previous, outcome.message).await? {
        MonitorStatusChanged {
            monitor_id: monitor.id,
            status: monitor.status,
            incident_id: incident.id,
        }
        .dispatch()
        .await?;
    }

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

/// Opens an incident when the monitor goes down and closes it on recovery. A first successful check has nothing to close.
async fn track_incident(
    monitor: &Monitor,
    previous: MonitorStatus,
    cause: Option<String>,
) -> laravel::Result<Option<Incident>> {
    let now = laravel::now();

    match (previous, monitor.status) {
        (MonitorStatus::Down, MonitorStatus::Down) => Ok(None),
        (_, MonitorStatus::Down) => {
            let incident = create!(Incident {
                monitor,
                cause,
                started_at: now
            })
            .await?;

            Ok(Some(incident))
        }
        (MonitorStatus::Down, MonitorStatus::Up) => {
            let open = monitor
                .incidents()
                .filter(Incident::resolved_at.is_null())
                .order_by(Incident::started_at.desc())
                .first()
                .await?;

            let Some(mut incident) = open else {
                return Ok(None);
            };

            update!(incident { resolved_at: now }).await?;

            Ok(Some(incident))
        }
        _ => Ok(None),
    }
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
