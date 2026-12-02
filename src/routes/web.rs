use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{
    api_keys, command_palette, monitor_pauses, monitors, notification_channel_tests, notification_channels,
    public_status_pages, sessions, setup, status_pages,
};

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
        route.get("/notifications", notification_channels::index);
        route.get("/notifications/create", notification_channels::create);
        route.post("/notifications", notification_channels::store);
        route.get(
            "/notifications/{notification_channel}/edit",
            notification_channels::edit,
        );
        route.put("/notifications/{notification_channel}", notification_channels::update);
        route.delete("/notifications/{notification_channel}", notification_channels::destroy);
        route.post(
            "/notifications/{notification_channel}/test",
            notification_channel_tests::store,
        );
        route.get("/status-pages", status_pages::index);
        route.get("/status-pages/create", status_pages::create);
        route.post("/status-pages", status_pages::store);
        route.get("/status-pages/{status_page}/edit", status_pages::edit);
        route.put("/status-pages/{status_page}", status_pages::update);
        route.delete("/status-pages/{status_page}", status_pages::destroy);
        route.get("/api-keys", api_keys::index);
        route.post("/api-keys", api_keys::store);
        route.delete("/api-keys/{api_key}", api_keys::destroy);
        route.get("/command-palette", command_palette::show);
        route.post("/logout", sessions::destroy);
    });

    route.get("/status/{status_page:slug}", public_status_pages::show);

    route.fallback(async || laravel::abort(404));
}
