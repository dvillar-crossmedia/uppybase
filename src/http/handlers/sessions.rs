use std::net::IpAddr;

use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::actions::logs::{self, Actor, Event};
use crate::http::handlers::{dashboard, setup, two_factor_challenges};
use crate::models::User;

/// Wrong passwords and wrong two-factor codes count against the same limit.
pub const LOGIN_LIMIT: Limit = Limit::per_minute(5);

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create() -> laravel::Result<Response> {
    if !User::query().exists().await? {
        return Ok(redirect!(setup::create).into_response());
    }

    let keycloak_enabled = laravel::config().section::<crate::config::keycloak::Keycloak>().enabled;
    Ok(inertia::render("auth/Login", props! { keycloak_enabled }).into_response())
}

pub async fn store(auth: Auth<User>, session: Session, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let ip = login.request().ip();
    let key = throttle_key(&login.email, ip);

    rate_limit::check(&key, LOGIN_LIMIT).await??;

    let Some(user) = auth.validate(&login.email, &login.password).await? else {
        rate_limit::hit(&key, LOGIN_LIMIT).await?;
        record_failure(&login.email, ip).await?;
        invalid!(email => "These credentials do not match our records.");
    };

    if user.oidc_subject.is_some() {
        rate_limit::hit(&key, LOGIN_LIMIT).await?;
        record_failure(&login.email, ip).await?;
        invalid!(email => "Use Keycloak to sign in to this account.");
    }

    // The counter is only cleared once the second step succeeds, so knowing the password doesn't reset it...
    if user.has_two_factor() {
        two_factor_challenges::begin(&session, &user, login.remember)?;

        return Ok(redirect!(two_factor_challenges::create));
    }

    rate_limit::clear(&key).await?;
    auth.login(&user).remember(login.remember).await?;
    logs::record(Event::SignedIn).by(Actor::user(&user, ip)).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn destroy(auth: Auth<User>, session: Session, inertia: Inertia) -> laravel::Result<Response> {
    let keycloak_login = session.has(crate::http::handlers::keycloak_sessions::ISSUER);
    logs::record(Event::SignedOut).await?;
    auth.logout().await?;

    inertia.clear_history();

    let config = laravel::config().section::<crate::config::keycloak::Keycloak>().clone();
    if keycloak_login && config.enabled && config.issuer.starts_with("https://") {
        return Ok(inertia::location(config.logout_url()?).into_response());
    }
    Ok(redirect!(create).into_response())
}

/// The address that was typed is only kept when it is someone's: people now and then type their password there.
async fn record_failure(email: &str, ip: IpAddr) -> laravel::Result<()> {
    let entry = logs::record(Event::SignInFailed).by(Actor::unknown(ip));

    match User::first_where(User::email.eq(email)).await? {
        Some(user) => entry.on(&user).await,
        None => entry.await,
    }
}

pub fn throttle_key(email: &str, ip: IpAddr) -> String {
    format!("login:{email}|{ip}")
}
