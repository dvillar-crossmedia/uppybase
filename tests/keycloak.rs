use app::config::keycloak::Keycloak;
use app::http::handlers::keycloak_sessions::{self, Callback, Pending};
use app::models::{Role, User};
use laravel::model::create;
use laravel::testing::prelude::*;

fn enabled_app() -> Application {
    app::testing::configure()
        .with_envs([
            ("APP_URL", "https://localhost"),
            ("KEYCLOAK_ENABLED", "true"),
            ("KEYCLOAK_ISSUER", "https://identity.example.test/realms/test"),
            ("KEYCLOAK_CLIENT_ID", "uppybase"),
            ("KEYCLOAK_CLIENT_SECRET", "test-only"),
            ("KEYCLOAK_ADMIN_GROUP", "/ssl-monitoring-admins"),
            ("KEYCLOAK_VIEWER_GROUP", "/ssl-monitoring-viewers"),
        ])
        .create()
}

#[laravel::test]
async fn disabled_keycloak_is_not_offered_or_accessible(app: Application) -> laravel::Result<()> {
    User::factory().create().await?;
    app.get("/login")
        .await
        .assert_inertia()
        .equals("keycloak_enabled", false);
    app.get("/auth/keycloak").await.assert_not_found();
    Ok(())
}

#[laravel::test(app = enabled_app)]
async fn keycloak_button_is_offered_and_local_login_still_works(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/login")
        .await
        .assert_inertia()
        .equals("keycloak_enabled", true);
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user);
    Ok(())
}

#[laravel::test(app = enabled_app)]
async fn callback_without_pending_state_is_rejected(app: Application) {
    app.get("/auth/keycloak/callback?state=forged&code=forged")
        .await
        .assert_forbidden()
        .assert_guest();
}

#[laravel::test(app = enabled_app)]
async fn state_expiry_provider_errors_and_config_changes_are_rejected(_app: Application) {
    let config = laravel::config().section::<Keycloak>().clone();
    let mut pending = Pending {
        state: "secret-state".into(),
        nonce: "nonce".into(),
        verifier: "verifier".into(),
        issuer: config.issuer.clone(),
        client_id: config.client_id.clone(),
        callback: config.callback_url(),
        expires_at: 200,
    };
    let mut callback = Callback {
        code: Some("code".into()),
        state: Some("secret-state".into()),
        error: None,
    };
    assert!(keycloak_sessions::valid_attempt(&pending, &callback, &config, 100));
    assert!(!keycloak_sessions::valid_attempt(&pending, &callback, &config, 200));
    callback.state = Some("wrong".into());
    assert!(!keycloak_sessions::valid_attempt(&pending, &callback, &config, 100));
    callback.state = Some("secret-state".into());
    callback.error = Some("access_denied".into());
    assert!(!keycloak_sessions::valid_attempt(&pending, &callback, &config, 100));
    callback.error = None;
    pending.client_id = "other".into();
    assert!(!keycloak_sessions::valid_attempt(&pending, &callback, &config, 100));
}

#[laravel::test(app = enabled_app)]
async fn group_membership_is_exact_and_denies_by_default(_app: Application) {
    let config = laravel::config().section::<Keycloak>().clone();
    assert_eq!(config.role(&[]), None);
    assert_eq!(config.role(&["/ssl-monitoring-admins/child".into()]), None);
    assert_eq!(config.role(&["/ssl-monitoring-admins".into()]), Some(Role::Admin));
    assert_eq!(config.role(&["/ssl-monitoring-viewers".into()]), Some(Role::Viewer));
}

#[laravel::test(app = enabled_app)]
async fn identity_is_stable_across_email_changes_and_roles_are_synchronized(_app: Application) -> laravel::Result<()> {
    let issuer = "https://identity.example.test/realms/test";
    let first = keycloak_sessions::provision(issuer, "subject-1", "Person", "first@example.test", Role::Admin).await?;
    let second =
        keycloak_sessions::provision(issuer, "subject-1", "Person", "second@example.test", Role::Viewer).await?;
    assert_eq!(first.id, second.id);
    assert_eq!(second.email, "second@example.test");
    assert_eq!(second.role, Role::Viewer);
    Ok(())
}

#[laravel::test(app = enabled_app)]
async fn matching_email_never_links_or_takes_over_an_existing_account(_app: Application) -> laravel::Result<()> {
    let local = User::factory().create().await?;
    assert!(
        keycloak_sessions::provision(
            "https://identity.example.test/realms/test",
            "new-subject",
            "Person",
            &local.email,
            Role::Admin
        )
        .await
        .is_err()
    );
    assert!(User::find_or_fail(local.id).await?.oidc_subject.is_none());
    Ok(())
}

#[laravel::test(app = enabled_app)]
async fn keycloak_accounts_cannot_use_password_login_even_after_a_reset(app: Application) -> laravel::Result<()> {
    let user =
        create!(User::factory() { oidc_issuer: "https://identity.example.test/realms/test", oidc_subject: "subject" })
            .await?;
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_invalid(&["email"])
        .assert_guest();
    Ok(())
}

#[laravel::test(app = enabled_app)]
async fn expired_keycloak_sessions_are_rejected_and_local_accounts_are_unaffected(
    app: Application,
) -> laravel::Result<()> {
    let user =
        create!(User::factory() { oidc_issuer: "https://identity.example.test/realms/test", oidc_subject: "subject" })
            .await?;
    app.get("/")
        .acting_as(&user)
        .with_session(json!({"keycloak_issuer": "https://identity.example.test/realms/test", "keycloak_expires_at": 1}))
        .await
        .assert_redirect_to("/login")
        .assert_guest();
    let local = User::factory().create().await?;
    app.get("/").acting_as(&local).await.assert_ok();
    Ok(())
}

#[laravel::test(app = enabled_app)]
async fn valid_keycloak_session_can_read_but_cannot_edit_identity_or_roles(app: Application) -> laravel::Result<()> {
    let user =
        create!(User::factory() { oidc_issuer: "https://identity.example.test/realms/test", oidc_subject: "subject" })
            .await?;
    let session = json!({"keycloak_issuer": "https://identity.example.test/realms/test", "keycloak_expires_at": laravel::now().timestamp().as_second() + 60});
    app.get("/")
        .acting_as(&user)
        .with_session(session.clone())
        .await
        .assert_ok();
    app.put("/settings/profile")
        .acting_as(&user)
        .with_session(session.clone())
        .form([("name", "Other"), ("email", "other@example.test")])
        .await
        .assert_forbidden();
    app.put(format!("/settings/team/{}", user.id))
        .acting_as(&user)
        .with_session(session)
        .form([("role", "viewer")])
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test(app = enabled_app)]
async fn federated_logout_clears_the_local_session_and_redirects_to_keycloak(app: Application) -> laravel::Result<()> {
    let user =
        create!(User::factory() { oidc_issuer: "https://identity.example.test/realms/test", oidc_subject: "subject" })
            .await?;
    let session = json!({"keycloak_issuer": "https://identity.example.test/realms/test", "keycloak_expires_at": laravel::now().timestamp().as_second() + 60});
    let url = laravel::config().section::<Keycloak>().logout_url()?;
    app.post("/logout")
        .acting_as(&user)
        .with_session(session)
        .await
        .assert_redirect_to(url)
        .assert_guest();
    Ok(())
}

#[laravel::test]
async fn disabling_keycloak_invalidates_existing_federated_sessions(app: Application) -> laravel::Result<()> {
    let user =
        create!(User::factory() { oidc_issuer: "https://identity.example.test/realms/test", oidc_subject: "subject" })
            .await?;
    app.get("/").acting_as(&user)
        .with_session(json!({"keycloak_issuer": "https://identity.example.test/realms/test", "keycloak_expires_at": laravel::now().timestamp().as_second() + 60}))
        .await.assert_redirect_to("/login").assert_guest();
    Ok(())
}
