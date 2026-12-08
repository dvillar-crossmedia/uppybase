use std::time::Duration;

use openidconnect::core::{CoreClient, CoreGenderClaim, CoreProviderMetadata};
use openidconnect::reqwest;
use openidconnect::{ClientId, ClientSecret, EndpointMaybeSet, EndpointNotSet, EndpointSet, IssuerUrl, RedirectUrl};
use serde::{Deserialize, Serialize};

use crate::config::keycloak::Keycloak;
use crate::models::Role;

pub type Client =
    CoreClient<EndpointSet, EndpointNotSet, EndpointNotSet, EndpointNotSet, EndpointMaybeSet, EndpointMaybeSet>;
pub type Profile = openidconnect::UserInfoClaims<Groups, CoreGenderClaim>;

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Groups {
    #[serde(default)]
    pub groups: Vec<String>,
}

impl openidconnect::AdditionalClaims for Groups {}

impl Keycloak {
    pub fn callback_url(&self) -> String {
        format!(
            "{}/auth/keycloak/callback",
            laravel::config().app.url.trim_end_matches('/')
        )
    }

    pub fn validate(&self) -> laravel::Result<()> {
        if !self.enabled {
            laravel::abort!(404);
        }
        if self.client_id.is_empty()
            || self.client_secret.is_empty()
            || (self.admin_group.is_empty() && self.viewer_group.is_empty())
        {
            return Err(laravel::Error::msg(
                "Keycloak requires client credentials and an allowed group",
            ));
        }
        if !self.issuer.starts_with("https://") || !self.callback_url().starts_with("https://") {
            return Err(laravel::Error::msg("Keycloak issuer and APP_URL must use HTTPS"));
        }
        if !self.admin_group.is_empty() && self.admin_group == self.viewer_group {
            return Err(laravel::Error::msg("Keycloak admin and viewer groups must differ"));
        }
        Ok(())
    }

    pub fn role(&self, groups: &[String]) -> Option<Role> {
        if !self.admin_group.is_empty() && groups.contains(&self.admin_group) {
            Some(Role::Admin)
        } else if !self.viewer_group.is_empty() && groups.contains(&self.viewer_group) {
            Some(Role::Viewer)
        } else {
            None
        }
    }

    pub fn logout_url(&self) -> laravel::Result<String> {
        let mut url = reqwest::Url::parse(&format!(
            "{}/protocol/openid-connect/logout",
            self.issuer.trim_end_matches('/')
        ))?;
        url.query_pairs_mut()
            .append_pair("client_id", &self.client_id)
            .append_pair(
                "post_logout_redirect_uri",
                &format!("{}/login", laravel::config().app.url.trim_end_matches('/')),
            );
        Ok(url.into())
    }
}

pub fn http_client() -> laravel::Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(15))
        .build()?)
}

pub async fn client(config: &Keycloak, http: &reqwest::Client) -> laravel::Result<Client> {
    config.validate()?;
    let metadata = CoreProviderMetadata::discover_async(IssuerUrl::new(config.issuer.clone())?, http)
        .await
        .map_err(|_| laravel::abort_with(502, "Keycloak discovery failed. Try again later."))?;
    // Provider-controlled destinations must stay on the configured HTTPS origin...
    let issuer = reqwest::Url::parse(&config.issuer)?;
    let mut endpoints = vec![metadata.authorization_endpoint().url(), metadata.jwks_uri().url()];
    if let Some(endpoint) = metadata.token_endpoint() {
        endpoints.push(endpoint.url());
    }
    if let Some(endpoint) = metadata.userinfo_endpoint() {
        endpoints.push(endpoint.url());
    }
    if endpoints
        .iter()
        .any(|url| url.scheme() != "https" || url.origin() != issuer.origin())
    {
        return Err(laravel::Error::msg(
            "Keycloak discovery endpoints must share the configured HTTPS origin",
        ));
    }
    Ok(CoreClient::from_provider_metadata(
        metadata,
        ClientId::new(config.client_id.clone()),
        Some(ClientSecret::new(config.client_secret.clone())),
    )
    .set_redirect_uri(RedirectUrl::new(config.callback_url())?))
}
