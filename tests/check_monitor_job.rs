use app::jobs::CheckMonitor;
use app::models::{CheckResult, JsonAssertion, Monitor, MonitorStatus, Probe};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use tokio::net::TcpListener;

fn http(expected_status: Option<u16>, keyword: Option<&str>) -> Probe {
    Probe::Http {
        url: "https://example.com/health".into(),
        expected_status,
        keyword: keyword.map(Into::into),
        json: None,
    }
}

fn http_json(path: &str, equals: &str) -> Probe {
    Probe::Http {
        url: "https://example.com/health".into(),
        expected_status: None,
        keyword: None,
        json: Some(JsonAssertion {
            path: path.into(),
            equals: equals.into(),
        }),
    }
}

async fn check(app: &Application, monitor: &Monitor) -> laravel::Result<Monitor> {
    app.job(CheckMonitor { monitor_id: monitor.id })
        .await
        .assert_succeeded();

    Monitor::find_or_fail(monitor.id).await
}

async fn latest_result(monitor: &Monitor) -> laravel::Result<CheckResult> {
    monitor
        .check_results()
        .order_by(CheckResult::checked_at.desc())
        .order_by(CheckResult::id.desc())
        .first_or_fail()
        .await
}

#[laravel::test]
async fn a_successful_response_marks_the_monitor_up(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("example.com/health", "OK");
    let monitor = Monitor::factory().create().await?;

    let monitor = check(&app, &monitor).await?;

    assert_eq!(monitor.status, MonitorStatus::Up);
    assert!(monitor.last_checked_at.is_some());
    assert!(monitor.status_changed_at.is_some());

    let result = latest_result(&monitor).await?;
    assert!(result.up);
    assert!(result.response_time_ms.is_some());

    Ok(())
}

#[laravel::test]
async fn an_error_status_marks_the_monitor_down(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("example.com/health", 503);
    let monitor = Monitor::factory().create().await?;

    let monitor = check(&app, &monitor).await?;

    assert_eq!(monitor.status, MonitorStatus::Down);
    assert_eq!(monitor.consecutive_failures, 1);

    let result = latest_result(&monitor).await?;
    assert!(!result.up);
    assert!(result.message.is_some_and(|message| message.contains("503")));

    Ok(())
}

#[laravel::test]
async fn an_expected_status_overrides_the_success_range(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("example.com/health", 401);
    let monitor = Monitor::factory().probing(http(Some(401), None)).create().await?;

    assert_eq!(check(&app, &monitor).await?.status, MonitorStatus::Up);

    Ok(())
}

#[laravel::test]
async fn a_missing_keyword_marks_the_monitor_down(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("example.com/health", "maintenance");
    let monitor = Monitor::factory().probing(http(None, Some("healthy"))).create().await?;

    assert_eq!(check(&app, &monitor).await?.status, MonitorStatus::Down);

    Ok(())
}

#[laravel::test]
async fn a_matching_json_value_marks_the_monitor_up(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with(
        "example.com/health",
        json!({ "services": { "database": { "status": "ok", "replicas": 3 } } }),
    );
    let text = Monitor::factory()
        .probing(http_json("services.database.status", "ok"))
        .create()
        .await?;
    let number = Monitor::factory()
        .probing(http_json("services.database.replicas", "3"))
        .create()
        .await?;

    assert_eq!(check(&app, &text).await?.status, MonitorStatus::Up);
    assert_eq!(check(&app, &number).await?.status, MonitorStatus::Up);

    Ok(())
}

#[laravel::test]
async fn a_different_json_value_marks_the_monitor_down(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("example.com/health", json!({ "status": "degraded" }));
    let monitor = Monitor::factory().probing(http_json("status", "ok")).create().await?;

    let monitor = check(&app, &monitor).await?;

    assert_eq!(monitor.status, MonitorStatus::Down);
    assert!(
        latest_result(&monitor)
            .await?
            .message
            .is_some_and(|message| message.contains("degraded"))
    );

    Ok(())
}

#[laravel::test]
async fn a_missing_json_path_marks_the_monitor_down(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("example.com/health", "not json");
    let monitor = Monitor::factory().probing(http_json("status", "ok")).create().await?;

    assert_eq!(check(&app, &monitor).await?.status, MonitorStatus::Down);

    Ok(())
}

#[laravel::test]
async fn an_unreachable_host_marks_the_monitor_down(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("example.com/*", client::failed_connection());
    let monitor = Monitor::factory().create().await?;

    assert_eq!(check(&app, &monitor).await?.status, MonitorStatus::Down);

    Ok(())
}

#[laravel::test]
async fn retries_delay_the_down_status(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("example.com/health", 500);
    let monitor = create!(Monitor::factory() { retries: 2, status: MonitorStatus::Up }).await?;

    assert_eq!(check(&app, &monitor).await?.status, MonitorStatus::Up);
    assert_eq!(check(&app, &monitor).await?.status, MonitorStatus::Up);

    let monitor = check(&app, &monitor).await?;
    assert_eq!(monitor.status, MonitorStatus::Down);
    assert_eq!(monitor.consecutive_failures, 3);

    Ok(())
}

#[laravel::test]
async fn a_recovery_resets_the_failure_count(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("example.com/health", "OK");
    let monitor = create!(Monitor::factory() {
        status: MonitorStatus::Down,
        consecutive_failures: 4,
    })
    .await?;

    let monitor = check(&app, &monitor).await?;

    assert_eq!(monitor.status, MonitorStatus::Up);
    assert_eq!(monitor.consecutive_failures, 0);

    Ok(())
}

#[laravel::test]
async fn an_open_port_marks_a_tcp_monitor_up(app: Application) -> laravel::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let port = listener.local_addr()?.port();
    let monitor = Monitor::factory()
        .probing(Probe::Tcp {
            host: "127.0.0.1".into(),
            port,
        })
        .create()
        .await?;

    assert_eq!(check(&app, &monitor).await?.status, MonitorStatus::Up);

    drop(listener);
    assert_eq!(check(&app, &monitor).await?.status, MonitorStatus::Down);

    Ok(())
}

#[laravel::test]
async fn a_silent_push_monitor_is_marked_down(app: Application) -> laravel::Result<()> {
    let monitor = Monitor::factory().push().create().await?;

    assert_eq!(check(&app, &monitor).await?.status, MonitorStatus::Down);

    Ok(())
}

#[laravel::test]
async fn paused_monitors_are_not_checked(app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let monitor = Monitor::factory().paused().create().await?;

    assert_eq!(check(&app, &monitor).await?.status, MonitorStatus::Pending);
    http.assert_sent_count(0);

    Ok(())
}
