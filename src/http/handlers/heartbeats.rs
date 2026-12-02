use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::monitors;
use crate::models::Monitor;

pub async fn store(Params(token): Params<String>) -> laravel::Result<Json<Value>> {
    let monitor = Monitor::query()
        .filter(Monitor::push_token.eq(&token))
        .first_or_fail()
        .await?;

    monitors::record_heartbeat(monitor).await?;

    Ok(Json(json!({ "ok": true })))
}
