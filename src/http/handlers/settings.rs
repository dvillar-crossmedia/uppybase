use laravel::prelude::*;

use crate::http::handlers::profile;

/// Settings has no page of its own; it opens on the profile, which everyone may see.
pub async fn show() -> Redirect {
    redirect!(profile::edit)
}
