mod custom_domains;
mod handle_inertia_requests;

use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use custom_domains::{host_of, serve_custom_domains};
pub use handle_inertia_requests::HandleInertiaRequests;

use crate::models::User;

/// Lets only admins through. It runs after authentication, so a missing user is already handled.
#[middleware]
pub async fn require_admin(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    if !auth.user().await?.is_some_and(|user| user.is_admin()) {
        laravel::abort!(403);
    }

    Ok(next.run(request).await)
}
