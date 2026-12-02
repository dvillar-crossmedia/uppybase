use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::{SecurityHeaders, TrustHosts};
use laravel::{Application, inertia, model};

use crate::config::mail::Smtp;
use crate::config::proxies::Proxies;
use crate::http::middleware::{HandleInertiaRequests, serve_custom_domains};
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

            // Custom domains take TrustHosts' place, right after SecurityHeaders, so rejections keep those headers.
            middleware
                .remove::<TrustHosts>()
                .remove::<SecurityHeaders>()
                .prepend(serve_custom_domains)
                .prepend(SecurityHeaders);

            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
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
