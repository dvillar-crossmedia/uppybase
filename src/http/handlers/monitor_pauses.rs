use laravel::model::update;
use laravel::prelude::*;

use crate::http::toast;
use crate::models::Monitor;

pub async fn store(mut monitor: Monitor) -> laravel::Result<Redirect> {
    update!(monitor { paused: true }).await?;

    toast::warning("monitor_paused", &monitor.name)?;

    Ok(Redirect::back())
}

pub async fn destroy(mut monitor: Monitor) -> laravel::Result<Redirect> {
    update!(monitor {
        paused: false,
        next_check_at: laravel::now()
    })
    .await?;

    toast::success("monitor_resumed", &monitor.name)?;

    Ok(Redirect::back())
}
