use laravel::inertia::{self, Page, props};

use crate::actions::status_pages;
use crate::models::StatusPage;

pub async fn show(status_page: StatusPage) -> laravel::Result<Page> {
    if !status_page.published {
        return Err(laravel::abort(404));
    }

    let status = status_pages::public_status(&status_page).await?;

    Ok(inertia::render(
        "status/Show",
        props! {
            page => serde_json::json!({ "name": status_page.name, "description": status_page.description }),
            status,
        },
    ))
}
