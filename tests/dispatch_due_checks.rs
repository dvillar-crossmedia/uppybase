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
