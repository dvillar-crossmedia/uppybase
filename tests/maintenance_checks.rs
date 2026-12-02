use app::actions::monitors;
use app::events::MonitorStatusChanged;
use app::jobs::CheckMonitor;
use app::models::{MaintenanceWindow, Monitor, MonitorStatus};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::{event, queue};

#[laravel::test]
async fn monitors_under_maintenance_are_not_queued(_app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let covered = Monitor::factory().create().await?;
    let other = Monitor::factory().create().await?;
    let window = MaintenanceWindow::factory().create().await?;
    window.monitors().attach(&covered).await?;

    monitors::dispatch_due().await?;

    queue.assert_pushed_times::<CheckMonitor>(1);
    queue.assert_pushed_where::<CheckMonitor>(|job| job.monitor_id == other.id);

    Ok(())
}

#[laravel::test]
async fn a_window_over_all_monitors_covers_every_monitor(_app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    Monitor::factory().count(2).create().await?;
    MaintenanceWindow::factory().covering_all().create().await?;

    monitors::dispatch_due().await?;

    queue.assert_nothing_pushed();

    Ok(())
}

#[laravel::test]
async fn upcoming_and_past_windows_do_not_hold_checks_back(_app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let monitor = Monitor::factory().create().await?;
    let upcoming = create!(MaintenanceWindow::factory() {
        starts_at: laravel::now().plus(1.hour()),
        ends_at: laravel::now().plus(2.hours()),
    })
    .await?;
    let past = create!(MaintenanceWindow::factory() {
        starts_at: laravel::now().minus(2.hours()),
        ends_at: laravel::now().minus(1.hour()),
    })
    .await?;
    upcoming.monitors().attach(&monitor).await?;
    past.monitors().attach(&monitor).await?;

    monitors::dispatch_due().await?;

    queue.assert_pushed_where::<CheckMonitor>(|job| job.monitor_id == monitor.id);

    Ok(())
}

#[laravel::test]
async fn a_monitor_is_checked_right_after_its_window_ends(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let monitor = create!(Monitor::factory() {
        interval_seconds: 3600,
        next_check_at: laravel::now().plus(45.minutes()),
    })
    .await?;
    let window = create!(MaintenanceWindow::factory() {
        starts_at: laravel::now().minus(5.minutes()),
        ends_at: laravel::now().plus(10.minutes()),
    })
    .await?;
    window.monitors().attach(&monitor).await?;

    monitors::dispatch_due().await?;
    queue.assert_nothing_pushed();

    app.travel(10.minutes());
    monitors::dispatch_due().await?;
    queue.assert_pushed_where::<CheckMonitor>(|job| job.monitor_id == monitor.id);

    Ok(())
}

#[laravel::test]
async fn a_check_during_maintenance_records_nothing_and_alerts_nobody(app: Application) -> laravel::Result<()> {
    let events = event::fake();
    let _http = client::fake().with("example.com/health", 503);
    let monitor = create!(Monitor::factory() { status: MonitorStatus::Up }).await?;
    MaintenanceWindow::factory().covering_all().create().await?;

    app.job(CheckMonitor { monitor_id: monitor.id })
        .await
        .assert_succeeded();

    assert_eq!(Monitor::find_or_fail(monitor.id).await?.status, MonitorStatus::Up);
    app.assert_database_count("check_results", 0).await;
    app.assert_database_count("incidents", 0).await;
    events.assert_not_dispatched::<MonitorStatusChanged>();

    Ok(())
}

#[laravel::test]
async fn a_monitor_that_is_still_down_after_maintenance_keeps_its_incident(app: Application) -> laravel::Result<()> {
    let events = event::fake();
    let _http = client::fake().with("example.com/health", 503);
    let monitor = create!(Monitor::factory() { status: MonitorStatus::Up }).await?;

    app.job(CheckMonitor { monitor_id: monitor.id })
        .await
        .assert_succeeded();
    events.assert_dispatched_times::<MonitorStatusChanged>(1);

    create!(MaintenanceWindow::factory().covering_all() {
        starts_at: laravel::now(),
        ends_at: laravel::now().plus(30.minutes()),
    })
    .await?;
    app.travel(31.minutes());

    app.job(CheckMonitor { monitor_id: monitor.id })
        .await
        .assert_succeeded();

    assert_eq!(Monitor::find_or_fail(monitor.id).await?.status, MonitorStatus::Down);
    app.assert_database_count("incidents", 1).await;
    events.assert_dispatched_times::<MonitorStatusChanged>(1);

    Ok(())
}

#[laravel::test]
async fn heartbeats_during_maintenance_are_accepted_but_not_recorded(app: Application) -> laravel::Result<()> {
    let monitor = Monitor::factory().push().create().await?;
    let token = monitor.push_token.clone().unwrap();
    MaintenanceWindow::factory().covering_all().create().await?;

    app.post(format!("/api/push/{token}")).await.assert_ok();

    app.assert_database_count("check_results", 0).await;

    Ok(())
}

#[laravel::test]
async fn a_push_monitor_gets_a_full_grace_period_after_maintenance(app: Application) -> laravel::Result<()> {
    app.freeze_second();
    let monitor = create!(Monitor::factory().push() {
        interval_seconds: 60,
        timeout_seconds: 10,
    })
    .await?;
    let window = create!(MaintenanceWindow::factory() {
        starts_at: laravel::now().minus(1.hour()),
        ends_at: laravel::now().minus(5.seconds()),
    })
    .await?;
    window.monitors().attach(&monitor).await?;

    app.job(CheckMonitor { monitor_id: monitor.id })
        .await
        .assert_succeeded();

    let monitor = Monitor::find_or_fail(monitor.id).await?;
    assert_eq!(monitor.status, MonitorStatus::Pending);
    assert_eq!(monitor.next_check_at, window.ends_at.checked_add(70.seconds())?);
    app.assert_database_count("check_results", 0).await;

    app.travel(66.seconds());
    app.job(CheckMonitor { monitor_id: monitor.id })
        .await
        .assert_succeeded();

    assert_eq!(Monitor::find_or_fail(monitor.id).await?.status, MonitorStatus::Down);

    Ok(())
}
