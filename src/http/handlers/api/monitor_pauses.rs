use laravel::model::update;
use laravel::prelude::*;

use crate::http::handlers::api::monitors::MonitorResource;
use crate::models::Monitor;

pub async fn store(mut monitor: Monitor) -> laravel::Result<Json<MonitorResource>> {
    update!(monitor { paused: true }).await?;

    Ok(Json(MonitorResource::new(monitor).await?))
}

pub async fn destroy(mut monitor: Monitor) -> laravel::Result<Json<MonitorResource>> {
    update!(monitor {
        paused: false,
        next_check_at: laravel::now()
    })
    .await?;

    Ok(Json(MonitorResource::new(monitor).await?))
}
