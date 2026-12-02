use laravel::prelude::*;

use crate::http::handlers::{api_keys, users};
use crate::models::User;

/// Settings has no page of its own; it opens on the first section the person may see.
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    if user.is_admin() {
        return Ok(redirect!(users::index));
    }

    Ok(redirect!(api_keys::index))
}
