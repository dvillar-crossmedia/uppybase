use laravel::mail::{Mailable, Message};
use laravel::view::{data, view};

use crate::actions::alerts::Alert;
use crate::http::middleware::host_of;
use crate::models::Role;

/// The link that lets someone who forgot their password choose a new one.
pub struct ResetPassword {
    pub name: String,
    pub url: String,
}

impl Mailable for ResetPassword {
    fn build(&self) -> laravel::Result<Message> {
        let Self { name, url } = self;

        Ok(Message::new()
            .subject("Reset your uppybase password")
            .html(view(
                "mail.reset-password",
                data! { name, url, installation => installation() },
            ))
            .text(format!(
                "Hi {name},\n\n\
                 Someone asked to reset the password of your uppybase account. Choose a new one here:\n\
                 {url}\n\n\
                 The link works once and expires in 60 minutes. If you didn't ask for this, ignore this email \
                 and your password stays the same.",
            )))
    }
}

/// An offer to join, with the link that creates the account.
pub struct TeamInvitation {
    pub inviter: String,
    pub role: Role,
    pub url: String,
}

impl Mailable for TeamInvitation {
    fn build(&self) -> laravel::Result<Message> {
        let Self { inviter, url, .. } = self;
        let role = match self.role {
            Role::Admin => "an admin",
            Role::Viewer => "a viewer",
        };

        Ok(Message::new()
            .subject("You're invited to uppybase")
            .html(view(
                "mail.team-invitation",
                data! { inviter, role, url, installation => installation() },
            ))
            .text(format!(
                "{inviter} invited you to join uppybase as {role}.\n\n\
                 Create your account here:\n\
                 {url}\n\n\
                 The link works once and expires in 7 days. If you weren't expecting this, ignore this email.",
            )))
    }
}

/// What an email notification channel receives: a monitor going down or recovering, or a test.
pub struct AlertMail {
    pub alert: Alert,
}

impl Mailable for AlertMail {
    fn build(&self) -> laravel::Result<Message> {
        let alert = &self.alert;
        let time = alert.occurred_at.strftime("%-d %b %Y, %H:%M UTC").to_string();

        Ok(Message::new()
            .subject(&alert.title)
            .html(view(
                "mail.alert",
                data! { alert, time, installation => installation() },
            ))
            .text(alert.text()))
    }
}

/// The host of this installation's APP_URL, so recipients can tell which uppybase sent the email.
fn installation() -> String {
    host_of(&laravel::config().app.url)
}
