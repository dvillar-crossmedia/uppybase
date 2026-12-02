use laravel::prelude::*;
use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{Monitor, MonitorStatus, ProbeKind};

#[derive(Serialize)]
pub struct PaletteMonitor {
    id: Uuid,
    name: String,
    kind: ProbeKind,
    target: Option<String>,
    status: MonitorStatus,
    paused: bool,
}

/// Everything the command palette can jump to, fetched when it opens.
pub async fn show() -> laravel::Result<Json<Vec<PaletteMonitor>>> {
    let monitors = Monitor::query()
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
        })
        .collect();

    Ok(Json(monitors))
}
