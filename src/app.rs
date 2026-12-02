use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::{Application, inertia, model};
use serde_json::json;

use crate::config::mail::Smtp;
use crate::config::proxies::Proxies;
use crate::http::middleware::HandleInertiaRequests;
use crate::models::User;
use crate::routes;
use crate::support::smtp::SmtpTransport;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, config| {
            let proxies = config.section::<Proxies>();

            if !proxies.list().is_empty() {
                middleware.trust_proxies(proxies.list());
            }

            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
        .with_errors(|errors, _| {
            // A wrong method is refused before any route matches, so an API client would otherwise get an HTML page...
            errors.respond(|response, _error, request| {
                let is_html = response
                    .headers()
                    .get("content-type")
                    .is_some_and(|value| value.as_bytes().starts_with(b"text/html"));

                if !request.path().starts_with("/api/") || !is_html {
                    return response;
                }

                let status = response.status();
                let message = status.canonical_reason().unwrap_or("Error");

                (status, Json(json!({ "message": message }))).into_response()
            });
        })
        .with_services(|app| {
            app.mail().extend("smtp", async |app, _mailer| {
                SmtpTransport::new(app.config().section::<Smtp>())
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
