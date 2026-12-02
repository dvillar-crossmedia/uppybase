use app::models::{ApiKey, Monitor, StatusPage, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn token_for(user: &User) -> laravel::Result<String> {
    let token = ApiKey::generate_token();

    create!(ApiKey {
        user,
        name: "CI",
        token_hash: ApiKey::hash(&token),
        token_prefix: ApiKey::prefix(&token),
    })
    .await?;

    Ok(token)
}

#[laravel::test]
async fn status_pages_are_listed_with_their_monitors(app: Application) -> laravel::Result<()> {
    let viewer = User::factory().viewer().create().await?;
    let token = token_for(&viewer).await?;
    let page = create!(StatusPage::factory() { name: "Acme", slug: "acme" }).await?;
    create!(StatusPage::factory().unpublished() { name: "Draft" }).await?;
    let api = create!(Monitor::factory() { name: "API" }).await?;
    let web = create!(Monitor::factory() { name: "Website" }).await?;
    page.monitors().attach([&web, &api]).await?;

    app.get("/api/v1/status-pages")
        .token(&token)
        .await
        .assert_ok()
        .assert_json_count(2)
        .assert_json_path("0.name", "Acme")
        .assert_json_path("0.published", true)
        .assert_json_path("0.monitor_ids", json!([api.id, web.id]))
        .assert_json_path_where("0.url", |url: String| url.ends_with("/status/acme"))
        .assert_json_path("1.published", false)
        .assert_json_path("1.monitor_ids", json!([]));

    app.get(format!("/api/v1/status-pages/{}", page.id))
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("slug", "acme");

    Ok(())
}

#[laravel::test]
async fn a_status_page_can_be_created_updated_and_deleted(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let token = token_for(&admin).await?;
    let api = create!(Monitor::factory() { name: "API" }).await?;
    let web = create!(Monitor::factory() { name: "Website" }).await?;

    let created = app
        .post("/api/v1/status-pages")
        .token(&token)
        .json(json!({
            "name": "Acme status",
            "slug": "Acme",
            "published": true,
            "monitor_ids": [api.id, "01a23667-f4a3-79b4-9c4d-36eaba60ccf6"],
        }))
        .await;

    created
        .assert_created()
        .assert_json_path("slug", "acme")
        .assert_json_path("description", json!(null))
        .assert_json_path("monitor_ids", json!([api.id]));

    let page = StatusPage::query().first_or_fail().await?;
    let url = format!("/api/v1/status-pages/{}", page.id);

    app.put(&url)
        .token(&token)
        .json(json!({ "name": "Acme", "slug": "acme", "description": "All systems." }))
        .await
        .assert_ok()
        .assert_json_path("name", "Acme")
        .assert_json_path("description", "All systems.")
        .assert_json_path("published", true)
        .assert_json_path("monitor_ids", json!([api.id]));

    app.put(&url)
        .token(&token)
        .json(json!({ "name": "Acme", "slug": "acme", "published": false, "monitor_ids": [web.id] }))
        .await
        .assert_ok()
        .assert_json_path("published", false)
        .assert_json_path("monitor_ids", json!([web.id]));

    app.delete(&url).token(&token).await.assert_no_content();
    app.assert_database_count("status_pages", 0).await;
    app.assert_model_exists(&web).await;
    app.get(&url).token(&token).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn status_page_input_is_validated_like_the_form(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let token = token_for(&admin).await?;
    let taken = create!(StatusPage::factory() { slug: "taken" }).await?;
    let other = create!(StatusPage::factory() { slug: "other" }).await?;

    let cases = [
        (json!({ "slug": "acme" }), "name"),
        (json!({ "name": "Acme" }), "slug"),
        (json!({ "name": "Acme", "slug": "not a slug" }), "slug"),
        (json!({ "name": "Acme", "slug": "taken" }), "slug"),
        (
            json!({ "name": "Acme", "slug": "acme", "monitor_ids": ["nope"] }),
            "monitor_ids.0",
        ),
    ];

    for (body, field) in cases {
        app.post("/api/v1/status-pages")
            .token(&token)
            .json(body)
            .await
            .assert_unprocessable()
            .assert_invalid(&[field]);
    }

    app.put(format!("/api/v1/status-pages/{}", other.id))
        .token(&token)
        .json(json!({ "name": "Other", "slug": taken.slug }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["slug"]);
    app.put(format!("/api/v1/status-pages/{}", taken.id))
        .token(&token)
        .json(json!({ "name": "Taken", "slug": "taken" }))
        .await
        .assert_ok();

    app.assert_database_count("status_pages", 2).await;

    Ok(())
}

#[laravel::test]
async fn viewers_cannot_change_status_pages(app: Application) -> laravel::Result<()> {
    let viewer = User::factory().viewer().create().await?;
    let token = token_for(&viewer).await?;
    let page = StatusPage::factory().create().await?;
    let url = format!("/api/v1/status-pages/{}", page.id);
    let body = json!({ "name": "Mine", "slug": "mine" });

    app.post("/api/v1/status-pages")
        .token(&token)
        .json(body.clone())
        .await
        .assert_forbidden();
    app.put(&url).token(&token).json(body).await.assert_forbidden();
    app.delete(&url).token(&token).await.assert_forbidden();

    app.assert_model_exists(&page).await;
    app.assert_database_count("status_pages", 1).await;

    Ok(())
}
