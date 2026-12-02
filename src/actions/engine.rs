use laravel::cache;
use laravel::prelude::*;
use serde::Serialize;

const SCHEDULER: &str = "engine:scheduler";
const WORKER: &str = "engine:worker";

/// Whether the two background processes that make monitoring happen have reported in lately.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Health {
    pub scheduler: bool,
    pub worker: bool,
}

pub async fn health() -> laravel::Result<Health> {
    Ok(Health {
        scheduler: cache::get::<bool>(SCHEDULER).await?.is_some(),
        worker: cache::get::<bool>(WORKER).await?.is_some(),
    })
}

// Each beat expires on its own, so a process that dies simply stops being reported as alive...
pub async fn beat_scheduler() -> laravel::Result<()> {
    cache::put(SCHEDULER, true, 60.seconds()).await
}

pub async fn beat_worker() -> laravel::Result<()> {
    cache::put(WORKER, true, 60.seconds()).await
}
