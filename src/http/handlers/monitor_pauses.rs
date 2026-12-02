use laravel::model::update;
use laravel::prelude::*;

use crate::models::Monitor;

pub async fn store(mut monitor: Monitor) -> laravel::Result<Redirect> {
    update!(monitor { paused: true }).await?;

    Ok(Redirect::back())
}

pub async fn destroy(mut monitor: Monitor) -> laravel::Result<Redirect> {
    update!(monitor {
        paused: false,
        next_check_at: laravel::now()
    })
    .await?;

    Ok(Redirect::back())
}
