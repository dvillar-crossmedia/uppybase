use app::actions::monitors;
use app::jobs::CheckMonitor;
use app::models::Monitor;
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn due_monitors_are_queued_for_a_check(_app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let due = Monitor::factory().create().await?;
    let later = create!(Monitor::factory() { next_check_at: laravel::now().plus(5.minutes()) }).await?;

    monitors::dispatch_due().await?;

    queue.assert_pushed_times::<CheckMonitor>(1);
    queue.assert_pushed_where::<CheckMonitor>(|job| job.monitor_id == due.id);
    queue.assert_not_pushed_where::<CheckMonitor>(|job| job.monitor_id == later.id);

    Ok(())
}

#[laravel::test]
async fn paused_monitors_are_skipped(_app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    Monitor::factory().paused().create().await?;

    monitors::dispatch_due().await?;

    queue.assert_nothing_pushed();

    Ok(())
}

#[laravel::test]
async fn a_dispatched_monitor_waits_for_its_next_interval(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    create!(Monitor::factory() { interval_seconds: 60 }).await?;

    monitors::dispatch_due().await?;
    monitors::dispatch_due().await?;
    queue.assert_pushed_times::<CheckMonitor>(1);

    app.travel(61.seconds());
    monitors::dispatch_due().await?;
    queue.assert_pushed_times::<CheckMonitor>(2);

    Ok(())
}

#[laravel::test]
async fn a_monitor_keeps_its_rhythm_when_the_scheduler_is_late(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let _queue = queue::fake();
    let monitor = create!(Monitor::factory() { interval_seconds: 60 }).await?;
    let due = monitor.next_check_at;

    app.travel(4.seconds());
    monitors::dispatch_due().await?;
    assert_eq!(
        Monitor::find_or_fail(monitor.id).await?.next_check_at,
        due.plus(60.seconds())
    );

    // After a long outage the monitor is checked once and starts a fresh rhythm, without a backlog.
    app.travel(10.minutes());
    monitors::dispatch_due().await?;
    assert_eq!(
        Monitor::find_or_fail(monitor.id).await?.next_check_at.as_second(),
        laravel::now().plus(60.seconds()).timestamp().as_second()
    );

    Ok(())
}

#[laravel::test]
async fn the_overview_reports_whether_the_engine_is_alive(app: Application) -> laravel::Result<()> {
    let user = app::models::User::factory().create().await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("engine.scheduler", false)
        .equals("engine.worker", false);

    monitors::dispatch_due().await?;
    app.tick("worker-heartbeat").await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("engine.scheduler", true)
        .equals("engine.worker", true);

    app.travel(2.minutes());

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("engine.scheduler", false);

    Ok(())
}
