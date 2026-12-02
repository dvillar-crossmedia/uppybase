use laravel::inertia::{self, Page, props};

use crate::http::handlers::api::openapi;

pub async fn show() -> laravel::Result<Page> {
    Ok(inertia::render(
        "settings/ApiReference",
        props! { document => openapi::document()? },
    ))
}
