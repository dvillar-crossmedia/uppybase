use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::Serialize;

use crate::actions::monitors::{self as monitor_actions, MonitorSettings};
use crate::http::handlers::heartbeats;
use crate::models::{Monitor, MonitorStatus, Probe};

#[derive(Serialize)]
pub struct MonitorResource {
    id: Uuid,
    name: String,
    probe: Probe,
    interval_seconds: i32,
    timeout_seconds: i32,
    retries: i32,
    paused: bool,
    status: MonitorStatus,
    last_checked_at: Option<Timestamp>,
    status_changed_at: Option<Timestamp>,
    /// Where a push monitor's service reports in; absent for every other kind.
    push_url: Option<String>,
    created_at: Timestamp,
    updated_at: Timestamp,
}

impl MonitorResource {
    pub fn new(monitor: Monitor) -> laravel::Result<Self> {
        let push_url = match &monitor.push_token {
            Some(token) if monitor.probe == Probe::Push => Some(route!(heartbeats::store, token)?),
            _ => None,
        };

        Ok(Self {
            id: monitor.id,
            name: monitor.name,
            probe: monitor.probe,
            interval_seconds: monitor.interval_seconds,
            timeout_seconds: monitor.timeout_seconds,
            retries: monitor.retries,
            paused: monitor.paused,
            status: monitor.status,
            last_checked_at: monitor.last_checked_at,
            status_changed_at: monitor.status_changed_at,
            push_url,
            created_at: monitor.created_at,
            updated_at: monitor.updated_at,
        })
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct MonitorInput {
    #[validate(required, max_length(255))]
    name: String,
    probe: Probe,
    interval_seconds: Option<i32>,
    timeout_seconds: Option<i32>,
    retries: Option<i32>,
}

pub async fn index() -> laravel::Result<Json<Vec<MonitorResource>>> {
    let monitors = Monitor::query()
        .order_by(Monitor::name.asc())
        .order_by(Monitor::id.asc())
        .get()
        .await?;

    Ok(Json(
        monitors
            .into_iter()
            .map(MonitorResource::new)
            .collect::<laravel::Result<_>>()?,
    ))
}

pub async fn store(Valid(input): Valid<MonitorInput>) -> laravel::Result<(StatusCode, Json<MonitorResource>)> {
    let monitor = monitor_actions::create(input.settings()?).await?;

    Ok((StatusCode::CREATED, Json(MonitorResource::new(monitor)?)))
}

pub async fn show(monitor: Monitor) -> laravel::Result<Json<MonitorResource>> {
    Ok(Json(MonitorResource::new(monitor)?))
}

pub async fn update(monitor: Monitor, Valid(input): Valid<MonitorInput>) -> laravel::Result<Json<MonitorResource>> {
    let monitor = monitor_actions::update(monitor, input.settings()?).await?;

    Ok(Json(MonitorResource::new(monitor)?))
}

pub async fn destroy(monitor: Monitor) -> laravel::Result<StatusCode> {
    monitor.delete().await?;

    Ok(StatusCode::NO_CONTENT)
}

impl MonitorInput {
    fn settings(self) -> laravel::Result<MonitorSettings> {
        let settings = MonitorSettings {
            name: self.name,
            probe: self.probe,
            interval_seconds: self.interval_seconds.unwrap_or(60),
            timeout_seconds: self.timeout_seconds.unwrap_or(10),
            retries: self.retries.unwrap_or(0),
        };

        if let Some(problem) = settings.problem() {
            invalid!(probe => problem);
        }

        Ok(settings)
    }
}
