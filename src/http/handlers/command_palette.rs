use laravel::prelude::*;
use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{Monitor, MonitorStatus, ProbeKind, Tag};

#[derive(Serialize)]
pub struct PaletteMonitor {
    id: Uuid,
    name: String,
    kind: ProbeKind,
    target: Option<String>,
    status: MonitorStatus,
    paused: bool,
    tags: Vec<Tag>,
    group: Option<String>,
    environment: Option<String>,
}

/// Everything the command palette can jump to, fetched when it opens.
pub async fn show() -> laravel::Result<Json<Vec<PaletteMonitor>>> {
    let monitors = Monitor::query()
        .with((Monitor::tags, Monitor::group, Monitor::environment))
        .order_by(Monitor::name.asc())
        .order_by(Monitor::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|monitor| PaletteMonitor {
            id: monitor.id,
            target: monitor.probe.target(),
            kind: monitor.probe.kind(),
            name: monitor.name,
            status: monitor.status,
            paused: monitor.paused,
            tags: Tag::sorted(&monitor.tags),
            group: monitor.group.as_ref().map(|group| group.name.clone()),
            environment: monitor.environment.as_ref().map(|environment| environment.name.clone()),
        })
        .collect();

    Ok(Json(monitors))
}
