use app::models::{Monitor, MonitorStatus};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_heartbeat_marks_a_push_monitor_up(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let monitor = create!(Monitor::factory().push() {
        interval_seconds: 60,
        timeout_seconds: 10,
    })
    .await?;
    let token = monitor.push_token.clone().unwrap();

    app.post(format!("/api/push/{token}")).await.assert_ok();

    let monitor = Monitor::find_or_fail(monitor.id).await?;
    assert_eq!(monitor.status, MonitorStatus::Up);
    assert_eq!(
        monitor.next_check_at.as_second(),
        laravel::now().plus(70.seconds()).timestamp().as_second()
    );
    app.assert_database_has("check_results", json!({ "monitor_id": monitor.id, "up": true }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_plain_get_counts_as_a_heartbeat(app: Application) -> laravel::Result<()> {
    let monitor = Monitor::factory().push().create().await?;
    let token = monitor.push_token.clone().unwrap();

    app.get(format!("/api/push/{token}")).await.assert_ok();

    assert_eq!(Monitor::find_or_fail(monitor.id).await?.status, MonitorStatus::Up);

    Ok(())
}

#[laravel::test]
async fn an_unknown_token_is_rejected(app: Application) {
    app.post("/api/push/unknown").await.assert_not_found();
}
