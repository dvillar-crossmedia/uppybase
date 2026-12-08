# 0013. Keycloak identities use OIDC and remain distinct from local accounts

- Status: Accepted in the Crossmedia fork
- Date: 2026-12-08

## Context

The operator needs native Keycloak authentication, group-controlled roles and an independent local administrator for recovery. A proxy login leaves a second application login and does not provide an identity association.

## Decision

Use the `openidconnect` library for authorization code flow with S256 PKCE, state and nonce. Require HTTPS, discovery issuer verification, RS256 signatures, token audience and authorized-party validation, expiration, and access-token hash validation when supplied. Fetch groups and verified email from the provider's UserInfo endpoint with the verified ID token subject as its expected subject.

Store the immutable issuer/subject pair on the user with a unique database constraint. Never link an existing account by matching its email. Create an unusable random local password and explicitly reject password login for every federated user, including after password reset. Local accounts continue to work independently.

Map exact full group paths to admin or viewer, denying users in neither. Refresh profile and role on each OIDC login. Federated profile and role changes are rejected in the application. Browser access expires at ID token expiration or 15 minutes after login, whichever comes first, without a remember cookie. Keep no access, ID or refresh tokens after the callback.

## Consequences

- A local administrator must complete initial setup before OIDC login is offered. The deployment uses the interactive `setup:admin` command before publishing HTTPS; `/setup` remains available for upstream-style installations.
- Local and federated accounts must have different email addresses. Linking requires a separate explicit future design.
- Keycloak group or account revocation takes effect on the next login, bounded by the current browser session deadline. No token refresh or backchannel logout is implemented.
- Logout destroys the local session before redirecting to Keycloak's end-session endpoint. Without retaining an ID token, Keycloak may ask for logout confirmation.
- Existing API keys are independent credentials and must be revoked separately. Public status pages and heartbeat URLs retain their upstream behavior.
- The deployment uses rootless Podman Compose, isolated project volumes, Nginx HTTPS on 8501, and DNS-01 Certbot renewal using DigitalOcean. No shared identity or server configuration is changed by the development agent.
