use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn settings_opens_on_the_profile_for_everyone(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let viewer = User::factory().viewer().create().await?;

    app.get("/settings")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/settings/profile");
    app.get("/settings")
        .acting_as(&viewer)
        .await
        .assert_redirect_to("/settings/profile");
    app.get("/settings").await.assert_redirect_to("/login");

    Ok(())
}
