use laravel::prelude::*;
use laravel::queue::{Queueable, job};
use laravel::str::Uuid;

use crate::actions::{maintenance, monitors, probes};
use crate::models::{Monitor, Probe};

#[derive(Queueable)]
pub struct CheckMonitor {
    pub monitor_id: Uuid,
}

#[job(timeout = 2.minutes())]
impl CheckMonitor {
    async fn handle(self) -> laravel::Result<()> {
        let Some(mut monitor) = Monitor::find(self.monitor_id).await? else {
            return Ok(());
        };

        if monitor.paused || maintenance::current().await?.covers(monitor.id) {
            return Ok(());
        }

        if *monitor.probe == Probe::Push && monitors::defer_push_after_maintenance(&mut monitor).await? {
            return Ok(());
        }

        let outcome = probes::run(&monitor.probe, monitor.timeout_seconds.seconds()).await;
        let outcome = if monitor.inverted { outcome.inverted() } else { outcome };
        monitors::record(monitor, outcome).await?;

        Ok(())
    }
}
