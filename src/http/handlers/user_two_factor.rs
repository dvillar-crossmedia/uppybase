use laravel::prelude::*;

use crate::http::handlers::users;
use crate::http::toast;
use crate::models::User;

/// Lets an admin turn off someone's two-factor authentication after they lost their device.
pub async fn destroy(mut user: User) -> laravel::Result<Redirect> {
    user.disable_two_factor().await?;

    toast::success("two_factor_reset", &user.name)?;

    Ok(redirect!(users::index))
}
