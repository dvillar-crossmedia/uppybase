use laravel::mail;
use laravel::prelude::*;

use crate::http::handlers::accepted_invitations;
use crate::mail::TeamInvitation;
use crate::models::{Invitation, User};

/// Emails the invitee their link and returns it, so whoever invited them can also share it by hand.
pub async fn send(invitation: &Invitation, token: &str, inviter: &User) -> laravel::Result<String> {
    let url = route!(accepted_invitations::create, token)?;

    mail::to(&invitation.email)
        .queue(TeamInvitation {
            inviter: inviter.name.clone(),
            role: invitation.role,
            url: url.clone(),
        })
        .await?;

    Ok(url)
}
