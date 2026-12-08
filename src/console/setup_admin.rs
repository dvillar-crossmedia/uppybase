use laravel::console::{Console, command};
use laravel::model::create;

use crate::actions::logs::{self, Event};
use crate::models::{Role, User};

/// Create the first local administrator before exposing the web interface.
#[command("setup:admin")]
async fn setup_admin(console: &mut Console) -> laravel::Result<u8> {
    if User::query().exists().await? {
        console.error("Setup is already complete. No account was changed.");
        return Ok(1);
    }
    let name = console
        .ask("Administrator name")
        .required(true)
        .validate(|name: &String| {
            if name.len() <= 255 {
                Ok(())
            } else {
                Err("Use at most 255 bytes")
            }
        })
        .await?;
    let email = console
        .ask("Emergency account email (different from your Keycloak account)")
        .required(true)
        .validate(|email: &String| {
            if email.contains('@') && !email.chars().any(char::is_whitespace) && email.len() <= 255 {
                Ok(())
            } else {
                Err("Enter a valid email address")
            }
        })
        .await?
        .to_lowercase();
    let password = console
        .password("Emergency account password")
        .required(true)
        .validate(|password: &String| {
            if (16..=72).contains(&password.len()) {
                Ok(())
            } else {
                Err("Use between 16 and 72 bytes")
            }
        })
        .await?;
    let confirmation = console
        .password("Confirm emergency account password")
        .required(true)
        .await?;
    if password != confirmation {
        return Err(laravel::Error::msg("Passwords did not match; no account was created"));
    }
    let user = create!(User {
        name,
        email,
        password,
        role: Role::Admin,
        email_verified_at: laravel::now()
    })
    .await?;
    logs::record(Event::SetupCompleted).by_system().on(&user).await?;
    console.success("Local administrator created. Store the credentials in your password manager.");
    Ok(0)
}
