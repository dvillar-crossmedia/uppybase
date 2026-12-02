use app::models::{CheckResult, Incident, Monitor, MonitorEnvironment, MonitorGroup, MonitorStatus, StatusPage, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_published_page_is_public_and_hides_internals(app: Application) -> laravel::Result<()> {
    let page = create!(StatusPage::factory() { name: "Acme status", slug: "acme" }).await?;
    let api = create!(Monitor::factory() { name: "API", status: MonitorStatus::Up }).await?;
    let web = create!(Monitor::factory() { name: "Website", status: MonitorStatus::Down }).await?;
    let hidden = create!(Monitor::factory() { name: "Internal" }).await?;
    page.monitors().attach([&api, &web]).await?;

    create!(CheckResult::factory() { monitor: &api }).await?;
    create!(CheckResult::factory() { monitor: &web, up: false }).await?;
    create!(CheckResult::factory() { monitor: &hidden }).await?;
    create!(Incident {
        monitor: &web,
        cause: "Unexpected status 503",
        started_at: laravel::now().minus(1.hour()),
    })
    .await?;

    let response = app.get("/status/acme").await;

    response
        .assert_inertia()
        .component("status/Show")
        .equals("page.name", "Acme status")
        .equals("status.overall", "partial_outage")
        .has_count("status.monitors", 2)
        .equals("status.monitors.0.name", "API")
        .equals("status.monitors.0.uptime", 1.0)
        .has_count("status.monitors.0.buckets", 90)
        .equals("status.monitors.1.status", "down")
        .missing("status.monitors.0.target")
        .missing("status.monitors.0.id")
        .has_count("status.incidents", 1)
        .equals("status.incidents.0.monitor", "Website")
        .missing("status.incidents.0.cause");
    response
        .assert_dont_see("Internal")
        .assert_dont_see("503")
        .assert_dont_see("example.com");

    Ok(())
}

#[laravel::test]
async fn grouped_monitors_are_listed_under_their_group_without_environments(app: Application) -> laravel::Result<()> {
    let page = create!(StatusPage::factory() { slug: "acme" }).await?;
    let shop = create!(MonitorGroup::factory() { name: "Shop" }).await?;
    let billing = create!(MonitorGroup::factory() { name: "billing" }).await?;
    let staging = create!(MonitorEnvironment::factory() { name: "Staging" }).await?;
    let checkout = create!(Monitor::factory() {
        name: "Checkout",
        group_id: Some(shop.id),
        environment_id: Some(staging.id),
    })
    .await?;
    let invoices = create!(Monitor::factory() { name: "Invoices", group_id: Some(billing.id) }).await?;
    let api = create!(Monitor::factory() { name: "API" }).await?;
    page.monitors().attach([&checkout, &invoices, &api]).await?;

    let response = app.get("/status/acme").await;

    response
        .assert_inertia()
        .has_count("status.monitors", 3)
        .equals("status.monitors.0.name", "Invoices")
        .equals("status.monitors.0.group", "billing")
        .equals("status.monitors.1.name", "Checkout")
        .equals("status.monitors.1.group", "Shop")
        .equals("status.monitors.2.name", "API")
        .equals("status.monitors.2.group", json!(null))
        .missing("status.monitors.1.environment");
    response.assert_dont_see("Staging");

    Ok(())
}

#[laravel::test]
async fn a_page_without_groups_lists_its_monitors_by_name(app: Application) -> laravel::Result<()> {
    let page = create!(StatusPage::factory() { slug: "plain" }).await?;
    let web = create!(Monitor::factory() { name: "Website" }).await?;
    let api = create!(Monitor::factory() { name: "API" }).await?;
    page.monitors().attach([&web, &api]).await?;

    app.get("/status/plain")
        .await
        .assert_inertia()
        .equals("status.monitors.0.name", "API")
        .equals("status.monitors.0.group", json!(null))
        .equals("status.monitors.1.name", "Website")
        .equals("status.monitors.1.group", json!(null));

    Ok(())
}

#[laravel::test]
async fn unpublished_and_unknown_pages_are_not_found(app: Application) -> laravel::Result<()> {
    create!(StatusPage::factory().unpublished() { slug: "draft" }).await?;

    app.get("/status/draft").await.assert_not_found();
    app.get("/status/nope").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_overall_status_follows_the_monitors(app: Application) -> laravel::Result<()> {
    let cases = [
        ("all-up", vec![MonitorStatus::Up, MonitorStatus::Up], "operational"),
        (
            "all-down",
            vec![MonitorStatus::Down, MonitorStatus::Down],
            "major_outage",
        ),
        ("new", vec![MonitorStatus::Pending], "unknown"),
        ("empty", vec![], "unknown"),
    ];

    for (slug, statuses, overall) in cases {
        let page = create!(StatusPage::factory() { slug }).await?;

        for status in statuses {
            let monitor = create!(Monitor::factory() { status }).await?;
            page.monitors().attach(&monitor).await?;
        }

        app.get(format!("/status/{slug}"))
            .await
            .assert_inertia()
            .equals("status.overall", overall);
    }

    Ok(())
}

#[laravel::test]
async fn guests_cannot_manage_status_pages(app: Application) -> laravel::Result<()> {
    User::factory().create().await?;

    app.get("/status-pages").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn a_status_page_can_be_created_with_monitors(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let monitor = Monitor::factory().create().await?;

    app.post("/status-pages")
        .acting_as(&user)
        .json(json!({
            "name": "Acme status",
            "slug": "Acme",
            "description": "Live status of Acme services.",
            "published": true,
            "monitor_ids": [monitor.id, "01a23667-f4a3-79b4-9c4d-36eaba60ccf6"],
        }))
        .await
        .assert_redirect_to("/status-pages");

    let page = StatusPage::query().first_or_fail().await?;
    assert_eq!(page.slug, "acme");
    assert!(page.published);
    assert_eq!(page.monitors().get().await?.len(), 1);

    app.get("/status-pages")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("status-pages/Index")
        .equals("pages.0.slug", "acme")
        .equals("pages.0.monitors_count", 1);

    Ok(())
}

#[laravel::test]
async fn invalid_or_taken_addresses_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(StatusPage::factory() { slug: "taken" }).await?;

    for slug in ["taken", "has spaces", "-leading", ""] {
        app.post("/status-pages")
            .acting_as(&user)
            .json(json!({ "name": "A", "slug": slug }))
            .await
            .assert_invalid(&["slug"]);
    }

    app.assert_database_count("status_pages", 1).await;

    Ok(())
}

#[laravel::test]
async fn a_status_page_can_be_updated_and_deleted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let page = create!(StatusPage::factory() { slug: "acme" }).await?;
    let first = Monitor::factory().create().await?;
    let second = Monitor::factory().create().await?;
    page.monitors().attach(&first).await?;
    let url = format!("/status-pages/{}", page.id);

    app.get(format!("{url}/edit"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("status-pages/Edit")
        .equals("page.slug", "acme")
        .has_count("page.monitor_ids", 1)
        .has_count("monitors", 2);

    app.put(&url)
        .acting_as(&user)
        .json(json!({ "name": "Renamed", "slug": "acme", "published": false, "monitor_ids": [second.id] }))
        .await
        .assert_redirect_to("/status-pages");

    let page = StatusPage::find_or_fail(page.id).await?;
    assert_eq!(page.name, "Renamed");
    assert!(!page.published);
    assert_eq!(page.monitors().get().await?[0].id, second.id);

    app.delete(&url)
        .acting_as(&user)
        .await
        .assert_redirect_to("/status-pages");
    app.assert_database_count("status_pages", 0).await;
    app.assert_database_count("monitors", 2).await;

    Ok(())
}
