use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::http::toast;
use crate::models::{Invitation, User};

#[laravel::input]
#[validate(authenticated)]
pub struct ProfileChange {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    email: String,
}

pub async fn edit() -> Page {
    inertia::render("settings/Profile", props! {})
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<ProfileChange>,
) -> laravel::Result<Redirect> {
    if user.oidc_subject.is_some() {
        laravel::abort!(403, "Manage your name and email in Keycloak.");
    }
    // An open invitation for the address could no longer be accepted once someone has it...
    if form.email != user.email {
        Invitation::query()
            .filter(Invitation::email.eq(&form.email))
            .delete()
            .await?;
    }

    update!(user {
        name: &form.name,
        email: &form.email
    })
    .await?;

    toast::success("profile_updated", &user.name)?;

    Ok(redirect!(edit))
}
