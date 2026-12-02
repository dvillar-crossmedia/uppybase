use laravel::prelude::*;
use laravel::queue::{Queueable, job};
use laravel::str::Uuid;

use crate::actions::{monitors, probes};
use crate::models::Monitor;

#[derive(Queueable)]
pub struct CheckMonitor {
    pub monitor_id: Uuid,
}

#[job(timeout = 2.minutes())]
impl CheckMonitor {
    async fn handle(self) -> laravel::Result<()> {
        let Some(monitor) = Monitor::find(self.monitor_id).await? else {
            return Ok(());
        };

        if monitor.paused {
            return Ok(());
        }

        let outcome = probes::run(&monitor.probe, monitor.timeout_seconds.seconds()).await;
        monitors::record(monitor, outcome).await?;

        Ok(())
    }
}
