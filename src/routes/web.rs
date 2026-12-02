use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{command_palette, monitor_pauses, monitors, sessions, setup};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/setup", setup::create);
        route.post("/setup", setup::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/", monitors::index);
        route.get("/monitors/create", monitors::create);
        route.post("/monitors", monitors::store);
        route.get("/monitors/{monitor}", monitors::show);
        route.get("/monitors/{monitor}/edit", monitors::edit);
        route.put("/monitors/{monitor}", monitors::update);
        route.delete("/monitors/{monitor}", monitors::destroy);
        route.post("/monitors/{monitor}/pause", monitor_pauses::store);
        route.delete("/monitors/{monitor}/pause", monitor_pauses::destroy);
        route.get("/command-palette", command_palette::show);
        route.post("/logout", sessions::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
