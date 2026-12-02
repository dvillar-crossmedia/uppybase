use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use serde_json::json;

use crate::http::guards::ApiKeys;
use crate::http::handlers::api::{check_results, monitor_pauses, monitors};
use crate::http::handlers::heartbeats;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.post("/push/{token}", heartbeats::store);

    route
        .prefix("/v1")
        .middleware(Authenticate::via::<ApiKeys>())
        .middleware(Throttle::per_minute(120))
        .group(|route| {
            route.get("/monitors", monitors::index);
            route.post("/monitors", monitors::store);
            route.get("/monitors/{monitor}", monitors::show);
            route.put("/monitors/{monitor}", monitors::update);
            route.delete("/monitors/{monitor}", monitors::destroy);
            route.post("/monitors/{monitor}/pause", monitor_pauses::store);
            route.delete("/monitors/{monitor}/pause", monitor_pauses::destroy);
            route.get("/monitors/{monitor}/results", check_results::index);
        });
}
