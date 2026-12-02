use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::config::mail::Smtp;
use crate::http::middleware::{HandleInertiaRequests, example_middleware};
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
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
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
