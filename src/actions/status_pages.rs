use laravel::cache;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};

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
    pub generated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Overall {
    Operational,
    PartialOutage,
    MajorOutage,
    Unknown,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PublicMonitor {
    pub name: String,
    pub status: MonitorStatus,
    pub paused: bool,
    pub uptime: Option<f64>,
    pub buckets: Vec<Bucket>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PublicIncident {
    pub monitor: String,
    pub started_at: Timestamp,
    pub resolved_at: Option<Timestamp>,
}

/// A public page can be hit by anyone, so its 90-day aggregation is computed at most twice a minute.
pub async fn public_status(page: &StatusPage) -> laravel::Result<PublicStatus> {
    cache::remember(&page.cache_key(), 30.seconds(), async || summarize(page).await).await
}

async fn summarize(page: &StatusPage) -> laravel::Result<PublicStatus> {
    let mut monitors = page.monitors().get().await?;
    monitors.sort_by(|a, b| a.name.cmp(&b.name));
    let ids: Vec<Uuid> = monitors.iter().map(|monitor| monitor.id).collect();

    let mut history = uptime::daily_history(&ids, HISTORY_DAYS).await?;
    let incidents = recent_incidents(&monitors, &ids).await?;
    let overall = overall(&monitors);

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
                uptime: (checks > 0).then(|| (checks - failures) as f64 / checks as f64),
                buckets,
            }
        })
        .collect();

    Ok(PublicStatus {
        overall,
        monitors,
        incidents,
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

fn overall(monitors: &[Monitor]) -> Overall {
    let active: Vec<&Monitor> = monitors.iter().filter(|monitor| !monitor.paused).collect();
    let down = active
        .iter()
        .filter(|monitor| monitor.status == MonitorStatus::Down)
        .count();
    let up = active
        .iter()
        .filter(|monitor| monitor.status == MonitorStatus::Up)
        .count();

    match (down, up) {
        (0, 0) => Overall::Unknown,
        (0, _) => Overall::Operational,
        (down, _) if down == active.len() => Overall::MajorOutage,
        _ => Overall::PartialOutage,
    }
}

/// Everything a person or API client chooses about a status page. A `None` keeps what the page already has.
pub struct StatusPageSettings {
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub published: Option<bool>,
    pub monitor_ids: Option<Vec<Uuid>>,
}

pub async fn create(settings: StatusPageSettings) -> laravel::Result<StatusPage> {
    ensure_slug_is_free(&settings.slug, None).await?;

    let page = create!(StatusPage {
        name: settings.name,
        slug: settings.slug,
        description: settings.description,
        published: settings.published.unwrap_or(false),
    })
    .await?;

    let monitor_ids = existing_monitor_ids(settings.monitor_ids.unwrap_or_default()).await?;
    page.monitors().sync(&monitor_ids).await?;

    Ok(page)
}

pub async fn update(mut page: StatusPage, settings: StatusPageSettings) -> laravel::Result<StatusPage> {
    ensure_slug_is_free(&settings.slug, Some(page.id)).await?;

    let published = settings.published.unwrap_or(page.published);
    update!(page {
        name: settings.name,
        slug: settings.slug,
        description: settings.description,
        published,
    })
    .await?;

    if let Some(monitor_ids) = settings.monitor_ids {
        page.monitors().sync(&existing_monitor_ids(monitor_ids).await?).await?;
    }

    cache::forget(&page.cache_key()).await?;

    Ok(page)
}

pub async fn delete(page: StatusPage) -> laravel::Result<()> {
    cache::forget(&page.cache_key()).await?;
    page.delete().await?;

    Ok(())
}

async fn ensure_slug_is_free(slug: &str, own_id: Option<Uuid>) -> laravel::Result<()> {
    let holder = StatusPage::first_where(StatusPage::slug.eq(slug)).await?;

    if holder.is_some_and(|page| Some(page.id) != own_id) {
        invalid!(slug => "This address is already used by another status page.");
    }

    Ok(())
}

// Ids of monitors deleted while the form was open are dropped instead of failing the save...
async fn existing_monitor_ids(monitor_ids: Vec<Uuid>) -> laravel::Result<Vec<Uuid>> {
    Ok(Monitor::find_many(monitor_ids)
        .await?
        .iter()
        .map(|monitor| monitor.id)
        .collect())
}
