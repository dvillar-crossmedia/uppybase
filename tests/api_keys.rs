use app::models::{ApiKey, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_user_creates_a_key_and_sees_the_token_once(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app
        .post("/settings/api-keys")
        .acting_as(&user)
        .json(json!({ "name": "Terraform" }))
        .await;
    response.assert_redirect_to("/settings/api-keys");

    let key = ApiKey::query().first_or_fail().await?;
    assert_eq!(key.name, "Terraform");
    assert_eq!(key.user_id, user.id);
    assert_eq!(key.token_hash.len(), 64);
    assert!(key.token_prefix.starts_with("uppy_"));

    app.get("/settings/api-keys")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("settings/ApiKeys")
        .has_count("keys", 1)
        .equals("keys.0.name", "Terraform")
        .missing("keys.0.token_hash");

    Ok(())
}

#[laravel::test]
async fn users_only_see_and_delete_their_own_keys(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let key = create!(ApiKey {
        user: &owner,
        name: "CI",
        token_hash: ApiKey::hash("uppy_secret"),
        token_prefix: "uppy_secre",
    })
    .await?;
    let url = format!("/settings/api-keys/{}", key.id);

    app.get("/settings/api-keys")
        .acting_as(&other)
        .await
        .assert_inertia()
        .has_count("keys", 0);
    app.delete(&url).acting_as(&other).await.assert_not_found();
    app.assert_database_count("api_keys", 1).await;

    app.delete(&url)
        .acting_as(&owner)
        .await
        .assert_redirect_to("/settings/api-keys");
    app.assert_database_count("api_keys", 0).await;

    Ok(())
}

#[laravel::test]
async fn guests_cannot_manage_keys(app: Application) -> laravel::Result<()> {
    User::factory().create().await?;

    app.get("/settings/api-keys").await.assert_redirect_to("/login");

    Ok(())
}
