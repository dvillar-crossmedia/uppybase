use app::models::{Monitor, Tag, TagColor, User};
use laravel::model::create;
use laravel::testing::prelude::*;

fn ping_form(name: &str, tags: serde_json::Value) -> serde_json::Value {
    json!({
        "name": name,
        "kind": "ping",
        "host": "10.0.0.1",
        "interval_seconds": 60,
        "timeout_seconds": 10,
        "tags": tags,
    })
}

async fn tag_names(monitor_id: impl Into<laravel::str::Uuid>) -> laravel::Result<Vec<String>> {
    let monitor = Monitor::find_or_fail(monitor_id.into()).await?;
    let mut names: Vec<String> = monitor.tags().get().await?.into_iter().map(|tag| tag.name).collect();
    names.sort();

    Ok(names)
}

#[laravel::test]
async fn a_monitor_can_be_created_with_new_tags(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/monitors")
        .acting_as(&user)
        .json(ping_form(
            "Router",
            json!([{ "name": "network", "color": "cyan" }, { "name": " office " }, { "name": "Network" }]),
        ))
        .await
        .assert_redirect_to("/");

    let monitor = Monitor::query().first_or_fail().await?;
    assert_eq!(tag_names(monitor.id).await?, ["network", "office"]);

    let network = Tag::first_where(Tag::name.eq("network")).await?.unwrap();
    assert_eq!(network.color, TagColor::Cyan);
    let office = Tag::first_where(Tag::name.eq("office")).await?.unwrap();
    assert_eq!(office.color, TagColor::for_name("office"));

    Ok(())
}

#[laravel::test]
async fn updating_reuses_existing_tags_and_forgets_unused_ones(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let production = create!(Tag::factory() { name: "production", color: TagColor::Pink }).await?;
    let legacy = create!(Tag::factory() { name: "legacy" }).await?;
    let monitor = Monitor::factory().create().await?;
    let other = Monitor::factory().create().await?;
    monitor.tags().attach(&legacy).await?;
    other.tags().attach(&production).await?;

    app.put(format!("/monitors/{}", monitor.id))
        .acting_as(&user)
        .json(ping_form(
            "Router",
            json!([{ "name": "Production", "color": "orange" }, { "name": "eu" }]),
        ))
        .await
        .assert_redirect_to("/");

    assert_eq!(tag_names(monitor.id).await?, ["eu", "production"]);
    assert_eq!(tag_names(other.id).await?, ["production"]);
    assert_eq!(Tag::find_or_fail(production.id).await?.color, TagColor::Orange);
    app.assert_model_missing(&legacy).await;
    app.assert_database_count("tags", 2).await;

    Ok(())
}

#[laravel::test]
async fn a_form_without_tags_leaves_them_alone_and_too_long_names_are_rejected(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let tag = create!(Tag::factory() { name: "edge" }).await?;
    let monitor = Monitor::factory().create().await?;
    monitor.tags().attach(&tag).await?;

    app.put(format!("/monitors/{}", monitor.id))
        .acting_as(&user)
        .json(json!({
            "name": "Router",
            "kind": "ping",
            "host": "10.0.0.1",
            "interval_seconds": 60,
            "timeout_seconds": 10,
        }))
        .await
        .assert_redirect_to("/");
    assert_eq!(tag_names(monitor.id).await?, ["edge"]);

    app.put(format!("/monitors/{}", monitor.id))
        .acting_as(&user)
        .json(ping_form("Router", json!([{ "name": "x".repeat(33) }])))
        .await
        .assert_invalid(&["tags.0.name"]);

    Ok(())
}

#[laravel::test]
async fn deleting_a_monitor_forgets_tags_nobody_else_wears(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let shared = create!(Tag::factory() { name: "shared" }).await?;
    let own = create!(Tag::factory() { name: "own" }).await?;
    let monitor = Monitor::factory().create().await?;
    let other = Monitor::factory().create().await?;
    monitor.tags().attach([&shared, &own]).await?;
    other.tags().attach(&shared).await?;

    app.delete(format!("/monitors/{}", monitor.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/");

    app.assert_model_exists(&shared).await;
    app.assert_model_missing(&own).await;

    Ok(())
}

#[laravel::test]
async fn the_overview_shows_tags_and_filters_by_one(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let production = create!(Tag::factory() { name: "production", color: TagColor::Pink }).await?;
    let staging = create!(Tag::factory() { name: "staging" }).await?;
    let api = create!(Monitor::factory() { name: "API" }).await?;
    let web = create!(Monitor::factory() { name: "Website" }).await?;
    api.tags().attach([&production, &staging]).await?;
    web.tags().attach(&staging).await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("monitors", 2)
        .has_count("tags", 2)
        .equals("tags.0.name", "production")
        .equals("tag", json!(null))
        .has_count("monitors.0.tags", 2)
        .equals("monitors.0.tags.0.name", "production")
        .equals("monitors.0.tags.0.color", "pink");

    app.get("/?tag=production")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("tag", "production")
        .has_count("monitors", 1)
        .equals("monitors.0.name", "API")
        .has_count("tags", 2);

    app.get("/?tag=gone")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("tag", json!(null))
        .has_count("monitors", 2);

    Ok(())
}

#[laravel::test]
async fn the_detail_and_edit_pages_show_the_tags(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let tag = create!(Tag::factory() { name: "database", color: TagColor::Indigo }).await?;
    let monitor = Monitor::factory().create().await?;
    monitor.tags().attach(&tag).await?;

    app.get(format!("/monitors/{}", monitor.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("monitor.tags", 1)
        .equals("monitor.tags.0.name", "database")
        .equals("monitor.tags.0.color", "indigo");

    app.get(format!("/monitors/{}/edit", monitor.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("monitor.tags.0.name", "database")
        .has_count("tagOptions", 1);

    Ok(())
}
