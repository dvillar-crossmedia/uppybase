use laravel::prelude::*;

use crate::actions::badges::Badge;
use crate::actions::status_pages;
use crate::models::StatusPage;

#[laravel::query]
pub struct BadgeQuery {
    /// The left half of the badge; "status" unless given.
    #[validate(max_length(40))]
    pub label: Option<String>,
}

pub async fn show(status_page: StatusPage, Query(query): Query<BadgeQuery>) -> laravel::Result<Response> {
    if !status_page.published {
        return Err(laravel::abort(404));
    }

    let status = status_pages::public_status(&status_page).await?;
    let badge = Badge::for_page(query.label.unwrap_or_else(|| "status".into()), status.overall);

    Ok(image(&badge))
}

// A minute matches how fresh the page itself is, and keeps image proxies from serving a stale status for long...
pub fn image(badge: &Badge) -> Response {
    badge
        .svg()
        .with_headers([
            ("content-type", "image/svg+xml; charset=utf-8"),
            ("cache-control", "public, max-age=60"),
        ])
        .into_response()
}
