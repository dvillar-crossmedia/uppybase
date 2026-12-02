use laravel::model::update;
use laravel::str::Uuid;
use laravel::time::{Span, Timestamp};

use crate::models::{MaintenanceWindow, Monitor};

/// The windows in effect right now, read once and asked about many monitors.
pub struct Maintenance {
    windows: Vec<MaintenanceWindow>,
}

impl Maintenance {
    pub fn covers(&self, monitor_id: Uuid) -> bool {
        self.windows.iter().any(|window| window.covers(monitor_id))
    }

    pub fn is_empty(&self) -> bool {
        self.windows.is_empty()
    }

    /// The covered monitors, or `None` when a window covers all of them.
    fn monitor_ids(&self) -> Option<Vec<Uuid>> {
        if self.windows.iter().any(|window| window.all_monitors) {
            return None;
        }

        Some(
            self.windows
                .iter()
                .flat_map(|window| window.monitors.iter().map(|monitor| monitor.id))
                .collect(),
        )
    }
}

pub async fn current() -> laravel::Result<Maintenance> {
    let windows = MaintenanceWindow::query()
        .filter(!MaintenanceWindow::starts_at.is_future() & MaintenanceWindow::ends_at.is_future())
        .with(MaintenanceWindow::monitors)
        .get()
        .await?;

    Ok(Maintenance { windows })
}

/// Windows that are active or still to come, soonest first.
pub async fn ahead() -> laravel::Result<Vec<MaintenanceWindow>> {
    MaintenanceWindow::query()
        .filter(MaintenanceWindow::ends_at.is_future())
        .with(MaintenanceWindow::monitors)
        .order_by(MaintenanceWindow::starts_at.asc())
        .order_by(MaintenanceWindow::id.asc())
        .get()
        .await
}

/// Keeps every monitor under maintenance due, so the first scheduler run after its window checks it straight away.
pub async fn hold_due(maintenance: &Maintenance) -> laravel::Result<()> {
    if maintenance.is_empty() {
        return Ok(());
    }

    let now = laravel::now().timestamp();
    let held = Monitor::query().filter(Monitor::next_check_at.gt(now));
    let held = match maintenance.monitor_ids() {
        Some(ids) => held.filter(Monitor::id.is_in(ids)),
        None => held,
    };

    update!(held { next_check_at: now }).await?;

    Ok(())
}

/// When the latest window covering the monitor ended, if that was less than `within` ago.
pub async fn ended_within(monitor_id: Uuid, within: Span) -> laravel::Result<Option<Timestamp>> {
    let since = laravel::now().checked_sub(within)?.timestamp();

    let windows = MaintenanceWindow::query()
        .filter(MaintenanceWindow::ends_at.gt(since) & !MaintenanceWindow::ends_at.is_future())
        .with(MaintenanceWindow::monitors)
        .get()
        .await?;

    Ok(windows
        .iter()
        .filter(|window| window.covers(monitor_id))
        .map(|window| window.ends_at)
        .max())
}
