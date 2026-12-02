use app::models::{CheckResult, Monitor, MonitorStatus, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_see_the_overview(app: Application) -> laravel::Result<()> {
    User::factory().create().await?;

    app.get("/").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn the_overview_summarizes_the_last_day(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let user = User::factory().create().await?;
    let monitor = create!(Monitor::factory() { name: "API", status: MonitorStatus::Up }).await?;

    for (up, response_time_ms) in [(true, Some(100)), (true, Some(200)), (true, Some(300)), (false, None)] {
        create!(CheckResult::factory() {
            monitor: &monitor,
            up,
            response_time_ms,
            checked_at: laravel::now().minus(2.hours()),
        })
        .await?;
    }
    create!(CheckResult::factory() {
        monitor: &monitor,
        up: false,
        checked_at: laravel::now().minus(3.days()),
    })
    .await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("monitors/Index")
        .has_count("monitors", 1)
        .equals("monitors.0.name", "API")
        .equals("monitors.0.kind", "http")
        .equals("monitors.0.target", "https://example.com/health")
        .equals("monitors.0.status", "up")
        .equals("monitors.0.uptime", 0.75)
        .equals("monitors.0.avg_response_ms", 200)
        .has_count("monitors.0.buckets", 48)
        .missing("monitors.0.push_token");

    Ok(())
}

#[laravel::test]
async fn a_monitor_without_results_still_has_empty_buckets(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    Monitor::factory().push().create().await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("monitors.0.uptime", json!(null))
        .equals("monitors.0.target", json!(null))
        .has_count("monitors.0.buckets", 48)
        .equals("monitors.0.buckets.47.checks", 0);

    Ok(())
}
