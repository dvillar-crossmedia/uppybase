use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::http::handlers::{accepted_invitations, users};
use crate::http::toast;
use crate::models::{Invitation, Role, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewInvitation {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    role: Role,
}

pub async fn store(Valid(form): Valid<NewInvitation>) -> laravel::Result<Redirect> {
    if User::query().filter(User::email.eq(&form.email)).exists().await? {
        invalid!(email => "Someone with this email address already has an account.");
    }

    // Inviting the same address again replaces the earlier link, so only the newest one works...
    Invitation::query()
        .filter(Invitation::email.eq(&form.email))
        .delete()
        .await?;

    let token = laravel::str::random(48);

    create!(Invitation {
        email: &form.email,
        role: form.role,
        token_hash: Invitation::hash(&token),
        expires_at: laravel::now().plus(7.days()),
    })
    .await?;

    // The link exists only in this one response; afterwards only the token's hash is known...
    inertia::flash(
        "invitation",
        json!({ "email": form.email, "url": route!(accepted_invitations::create, &token)? }),
    )?;

    Ok(redirect!(users::index))
}

pub async fn destroy(invitation: Invitation) -> laravel::Result<Redirect> {
    toast::info("invitation_revoked", &invitation.email)?;
    invitation.delete().await?;

    Ok(redirect!(users::index))
}
