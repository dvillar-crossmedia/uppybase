use laravel::mail::{Mailable, Message};

use crate::models::Role;

/// The link that lets someone who forgot their password choose a new one.
pub struct ResetPassword {
    pub name: String,
    pub url: String,
}

impl Mailable for ResetPassword {
    fn build(&self) -> laravel::Result<Message> {
        Ok(Message::new().subject("Reset your uppybase password").text(format!(
            "Hi {},\n\n\
             Someone asked to reset the password of your uppybase account. Choose a new one here:\n\
             {}\n\n\
             The link works once and expires in 60 minutes. If you didn't ask for this, ignore this email \
             and your password stays the same.",
            self.name, self.url,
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
        let role = match self.role {
            Role::Admin => "an admin",
            Role::Viewer => "a viewer",
        };

        Ok(Message::new().subject("You're invited to uppybase").text(format!(
            "{} invited you to join uppybase as {role}.\n\n\
             Create your account here:\n\
             {}\n\n\
             The link works once and expires in 7 days. If you weren't expecting this, ignore this email.",
            self.inviter, self.url,
        )))
    }
}
