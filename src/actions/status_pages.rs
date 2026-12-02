use laravel::cache;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::actions::maintenance::{self, Maintenance};
use crate::actions::uptime::{self, Bucket};
use crate::models::{Incident, Monitor, MonitorStatus, StatusPage};

const HISTORY_DAYS: i64 = 90;
const INCIDENT_DAYS: i64 = 14;

/// What a visitor sees. It deliberately leaves out targets, check messages and incident causes.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PublicStatus {
    pub overall: Overall,
    pub monitors: Vec<PublicMonitor>,
    pub incidents: Vec<PublicIncident>,
    pub maintenance: Vec<PublicMaintenance>,
    pub generated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Overall {
    Operational,
    PartialOutage,
    MajorOutage,
    Maintenance,
    Unknown,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PublicMonitor {
    pub name: String,
    pub status: MonitorStatus,
    pub paused: bool,
    pub maintenance: bool,
    pub uptime: Option<f64>,
    pub buckets: Vec<Bucket>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PublicIncident {
    pub monitor: String,
    pub started_at: Timestamp,
    pub resolved_at: Option<Timestamp>,
}

/// Planned work that touches at least one monitor on the page, named only by the page's own monitors.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PublicMaintenance {
    pub title: String,
    pub description: Option<String>,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    pub active: bool,
    pub monitors: Vec<String>,
}

/// A public page can be hit by anyone, so its 90-day aggregation is computed at most twice a minute.
pub async fn public_status(page: &StatusPage) -> laravel::Result<PublicStatus> {
    cache::remember(&page.cache_key(), 30.seconds(), async || summarize(page).await).await
}

/// Planned maintenance changes what every page shows, so all cached payloads are dropped.
pub async fn forget_all() -> laravel::Result<()> {
    for page in StatusPage::query().get().await? {
        cache::forget(&page.cache_key()).await?;
    }

    Ok(())
}

async fn summarize(page: &StatusPage) -> laravel::Result<PublicStatus> {
    let mut monitors = page.monitors().get().await?;
    monitors.sort_by(|a, b| a.name.cmp(&b.name));
    let ids: Vec<Uuid> = monitors.iter().map(|monitor| monitor.id).collect();

    let mut history = uptime::daily_history(&ids, HISTORY_DAYS).await?;
    let incidents = recent_incidents(&monitors, &ids).await?;
    let current = maintenance::current().await?;
    let overall = overall(&monitors, &current);
    let maintenance = planned_maintenance(&monitors).await?;

    let monitors = monitors
        .into_iter()
        .map(|monitor| {
            let buckets = history.remove(&monitor.id).unwrap_or_default();
            let checks: i64 = buckets.iter().map(|bucket| bucket.checks).sum();
            let failures: i64 = buckets.iter().map(|bucket| bucket.failures).sum();

            PublicMonitor {
                name: monitor.name,
                status: monitor.status,
                paused: monitor.paused,
                maintenance: current.covers(monitor.id),
                uptime: (checks > 0).then(|| (checks - failures) as f64 / checks as f64),
                buckets,
            }
        })
        .collect();

    Ok(PublicStatus {
        overall,
        monitors,
        incidents,
        maintenance,
        generated_at: laravel::now().timestamp(),
    })
}

async fn recent_incidents(monitors: &[Monitor], ids: &[Uuid]) -> laravel::Result<Vec<PublicIncident>> {
    let since = laravel::now().minus(INCIDENT_DAYS.days()).timestamp();

    let incidents = Incident::query()
        .filter(Incident::monitor_id.is_in(ids.to_vec()) & Incident::started_at.ge(since))
        .order_by(Incident::started_at.desc())
        .limit(20)
        .get()
        .await?;

    Ok(incidents
        .into_iter()
        .filter_map(|incident| {
            let monitor = monitors.iter().find(|monitor| monitor.id == incident.monitor_id)?;

            Some(PublicIncident {
                monitor: monitor.name.clone(),
                started_at: incident.started_at,
                resolved_at: incident.resolved_at,
            })
        })
        .collect())
}

async fn planned_maintenance(monitors: &[Monitor]) -> laravel::Result<Vec<PublicMaintenance>> {
    let windows = maintenance::ahead().await?;

    Ok(windows
        .iter()
        .filter_map(|window| {
            let covered: Vec<String> = monitors
                .iter()
                .filter(|monitor| window.covers(monitor.id))
                .map(|monitor| monitor.name.clone())
                .collect();

            (!covered.is_empty()).then(|| PublicMaintenance {
                title: window.title.clone(),
                description: window.description.clone(),
                starts_at: window.starts_at,
                ends_at: window.ends_at,
                active: window.is_active(),
                monitors: covered,
            })
        })
        .take(10)
        .collect())
}

// Monitors under maintenance are left out like paused ones, so planned work never reads as an outage...
fn overall(monitors: &[Monitor], maintenance: &Maintenance) -> Overall {
    let (under_maintenance, active): (Vec<&Monitor>, Vec<&Monitor>) = monitors
        .iter()
        .filter(|monitor| !monitor.paused)
        .partition(|monitor| maintenance.covers(monitor.id));
    let down = active
        .iter()
        .filter(|monitor| monitor.status == MonitorStatus::Down)
        .count();
    let up = active
        .iter()
        .filter(|monitor| monitor.status == MonitorStatus::Up)
        .count();

    match (down, up) {
        (0, 0) if !under_maintenance.is_empty() => Overall::Maintenance,
        (0, 0) => Overall::Unknown,
        (0, _) => Overall::Operational,
        (down, _) if down == active.len() => Overall::MajorOutage,
        _ => Overall::PartialOutage,
    }
}
