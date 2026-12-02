use app::models::{Monitor, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_palette_lists_monitors_by_name(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Monitor::factory() { name: "Website" }).await?;
    create!(Monitor::factory().push() { name: "Backup" }).await?;

    app.get("/command-palette")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("0.name", "Backup")
        .assert_json_path("0.kind", "push")
        .assert_json_path("1.name", "Website")
        .assert_json_path("1.target", "https://example.com/health")
        .assert_json_missing_path("0.push_token");

    Ok(())
}

#[laravel::test]
async fn guests_cannot_read_the_palette(app: Application) -> laravel::Result<()> {
    User::factory().create().await?;

    app.get("/command-palette").await.assert_redirect_to("/login");

    Ok(())
}
