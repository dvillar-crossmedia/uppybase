use laravel::auth::Auth;
use laravel::inertia;
use laravel::model::{create, update};
use laravel::prelude::*;
use openidconnect::core::CoreAuthenticationFlow;
use openidconnect::{
    AccessTokenHash, AuthorizationCode, CsrfToken, Nonce, OAuth2TokenResponse, PkceCodeChallenge, PkceCodeVerifier,
    Scope, TokenResponse,
};
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;

use crate::actions::logs::{self, Actor, Event};
use crate::config::keycloak::Keycloak;
use crate::http::handlers::dashboard;
use crate::models::{Role, User};
use crate::support::keycloak;

pub const PENDING: &str = "keycloak_pending";
pub const EXPIRY: &str = "keycloak_expires_at";
pub const ISSUER: &str = "keycloak_issuer";

#[derive(Serialize, Deserialize)]
pub struct Pending {
    pub state: String,
    pub nonce: String,
    pub verifier: String,
    pub issuer: String,
    pub client_id: String,
    pub callback: String,
    pub expires_at: i64,
}

#[laravel::query]
pub struct Callback {
    pub code: Option<String>,
    pub state: Option<String>,
    pub error: Option<String>,
}

pub async fn create(session: Session) -> laravel::Result<Response> {
    if !User::query().exists().await? {
        return Ok(redirect!(crate::http::handlers::setup::create).into_response());
    }
    let config = laravel::config().section::<Keycloak>().clone();
    let http = keycloak::http_client()?;
    let client = keycloak::client(&config, &http).await?;
    let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
    let (url, state, nonce) = client
        .authorize_url(
            CoreAuthenticationFlow::AuthorizationCode,
            CsrfToken::new_random,
            Nonce::new_random,
        )
        .add_scope(Scope::new("profile".into()))
        .add_scope(Scope::new("email".into()))
        .set_pkce_challenge(challenge)
        .url();
    session.regenerate()?;
    session.put(
        PENDING,
        Pending {
            state: state.secret().clone(),
            nonce: nonce.secret().clone(),
            verifier: verifier.secret().clone(),
            issuer: config.issuer.clone(),
            client_id: config.client_id.clone(),
            callback: config.callback_url(),
            expires_at: laravel::now().timestamp().as_second() + 600,
        },
    );
    Ok(inertia::location(url.as_str()).into_response())
}

pub async fn store(
    auth: Auth<User>,
    session: Session,
    Query(input): Query<Callback>,
    request: Request,
) -> laravel::Result<Redirect> {
    let config = laravel::config().section::<Keycloak>().clone();
    config.validate()?;
    let pending = session.pull::<Pending>(PENDING);
    let Some(pending) =
        pending.filter(|pending| valid_attempt(pending, &input, &config, laravel::now().timestamp().as_second()))
    else {
        logs::record(Event::SignInFailed)
            .by(Actor::unknown(request.ip()))
            .with("step", "keycloak_state")
            .await?;
        laravel::abort!(403, "This Keycloak sign-in attempt is invalid or expired. Start again.");
    };
    let http = keycloak::http_client()?;
    let client = keycloak::client(&config, &http).await?;
    let token = client
        .exchange_code(AuthorizationCode::new(input.code.unwrap_or_default()))?
        .set_pkce_verifier(PkceCodeVerifier::new(pending.verifier))
        .request_async(&http)
        .await
        .map_err(|_| denied())?;
    let (subject, expires_at) = verify_token(&client, &token, &pending.nonce)?;
    let profile: keycloak::Profile = client
        .user_info(
            token.access_token().clone(),
            Some(openidconnect::SubjectIdentifier::new(subject.clone())),
        )?
        .request_async(&http)
        .await
        .map_err(|_| denied())?;
    let role = config.role(&profile.additional_claims().groups).ok_or_else(denied)?;
    if profile.email_verified() != Some(true) {
        return Err(denied());
    }
    let email = profile.email().ok_or_else(denied)?.as_str().to_lowercase();
    let name = profile
        .name()
        .and_then(|name| name.get(None))
        .map(|name| name.as_str())
        .unwrap_or(&email);
    let user = provision(&config.issuer, &subject, name, &email, role).await?;
    auth.login(&user).remember(false).await?;
    // An absolute deadline prevents an active browser extending access after group removal...
    session.put(EXPIRY, expires_at.min(laravel::now().timestamp().as_second() + 900));
    session.put(ISSUER, config.issuer.clone());
    logs::record(Event::SignedIn)
        .by(Actor::user(&user, request.ip()))
        .with("provider", "keycloak")
        .await?;
    Ok(redirect!(dashboard::show))
}

pub fn valid_attempt(pending: &Pending, input: &Callback, config: &Keycloak, now: i64) -> bool {
    input.error.is_none()
        && input
            .code
            .as_ref()
            .is_some_and(|code| !code.is_empty() && code.len() <= 8192)
        && input
            .state
            .as_ref()
            .is_some_and(|state| bool::from(pending.state.as_bytes().ct_eq(state.as_bytes())))
        && pending.expires_at > now
        && pending.issuer == config.issuer
        && pending.client_id == config.client_id
        && pending.callback == config.callback_url()
}

pub async fn provision(issuer: &str, subject: &str, name: &str, email: &str, role: Role) -> laravel::Result<User> {
    if email.len() > 255 || name.len() > 255 || subject.is_empty() || subject.len() > 255 || issuer.len() > 255 {
        return Err(denied());
    }
    let existing = User::first_where(User::oidc_issuer.eq(issuer) & User::oidc_subject.eq(subject)).await?;
    let collision = User::first_where(User::email.eq(email)).await?;
    if collision
        .as_ref()
        .is_some_and(|user| existing.as_ref().is_none_or(|existing| existing.id != user.id))
    {
        return Err(denied());
    }
    if let Some(mut user) = existing {
        update!(user {
            name,
            email,
            role,
            email_verified_at: laravel::now()
        })
        .await?;
        return Ok(user);
    }
    let mut random = [0u8; 32];
    getrandom::fill(&mut random).map_err(|error| laravel::Error::msg(error.to_string()))?;
    let user = create!(User {
        name,
        email,
        role,
        email_verified_at: laravel::now(),
        password: hex::encode(random),
        oidc_issuer: issuer,
        oidc_subject: subject
    })
    .await?;
    logs::record(Event::KeycloakUserCreated).by_system().on(&user).await?;
    Ok(user)
}

fn denied() -> laravel::Error {
    laravel::abort_with(
        403,
        "Keycloak sign-in was not accepted. Check verified email, group membership and account conflicts.",
    )
}

pub fn verify_token(
    client: &keycloak::Client,
    token: &openidconnect::core::CoreTokenResponse,
    nonce: &str,
) -> laravel::Result<(String, i64)> {
    let id_token = token.id_token().ok_or_else(denied)?;
    let verifier = client
        .id_token_verifier()
        .set_allowed_algs([openidconnect::core::CoreJwsSigningAlgorithm::RsaSsaPkcs1V15Sha256]);
    let claims = id_token
        .claims(&verifier, &Nonce::new(nonce.to_owned()))
        .map_err(|_| denied())?;
    // The OIDC library deliberately leaves authorized-party policy to its caller...
    if claims
        .authorized_party()
        .is_some_and(|party| party != client.client_id())
        || (claims.audiences().len() > 1 && claims.authorized_party().is_none())
    {
        return Err(denied());
    }
    if let Some(expected) = claims.access_token_hash() {
        let actual = AccessTokenHash::from_token(
            token.access_token(),
            id_token.signing_alg().map_err(|_| denied())?,
            id_token.signing_key(&verifier).map_err(|_| denied())?,
        )
        .map_err(|_| denied())?;
        if actual != *expected {
            return Err(denied());
        }
    }
    Ok((claims.subject().as_str().to_owned(), claims.expiration().timestamp()))
}
