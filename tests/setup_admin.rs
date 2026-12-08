use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn command_bootstraps_a_local_administrator_before_publication(app: Application) -> laravel::Result<()> {
    app.command("setup:admin")
        .expects_question("Administrator name", "Operator")
        .expects_question(
            "Emergency account email (different from your Keycloak account)",
            "emergency@example.test",
        )
        .expects_password("Emergency account password", "local-test-password-123")
        .expects_password("Confirm emergency account password", "local-test-password-123")
        .await
        .assert_successful();
    let user = User::first_where(User::email.eq("emergency@example.test"))
        .await?
        .unwrap();
    assert!(user.is_admin());
    assert!(user.oidc_subject.is_none());
    Ok(())
}

#[laravel::test]
async fn command_never_overwrites_or_adds_accounts_after_setup(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.command("setup:admin").await.assert_exit_code(1);
    assert_eq!(User::query().count().await?, 1);
    assert_eq!(User::find_or_fail(user.id).await?.email, user.email);
    Ok(())
}
