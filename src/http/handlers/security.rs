use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;

pub async fn show(Authenticated(user): Authenticated<User>) -> Page {
    let recovery_codes_left = user.two_factor_recovery_codes.as_ref().map_or(0, |codes| codes.len());

    inertia::render(
        "settings/Security",
        props! {
            two_factor => json!({ "enabled": user.has_two_factor(), "recovery_codes_left": recovery_codes_left }),
        },
    )
}
