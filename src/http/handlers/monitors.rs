use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::validation::{Sometimes, invalid};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::actions::engine;
use crate::actions::groups;
use crate::actions::maintenance::{self, Maintenance};
use crate::actions::monitors::{self as monitor_actions, MonitorSettings};
use crate::actions::tags::TagChoice;
use crate::actions::uptime::{self, Bucket};
use crate::http::handlers::heartbeats;
use crate::http::toast;
use crate::models::{
    CheckResult, DisplayStatus, DnsRecordType, JsonAssertion, MaintenanceWindow, Monitor, MonitorEnvironment,
    MonitorGroup, MonitorStatus, NotificationChannel, Occurrence, Probe, ProbeKind, Tag,
};

const BUCKET_SECONDS: i64 = 30 * 60;
const BUCKETS: i64 = 48;
const RECENT_RESULTS: u64 = 50;

/// How far back the detail page looks, and how finely it slices that window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
pub enum Range {
    #[default]
    #[serde(rename = "24h")]
    Day,
    #[serde(rename = "7d")]
    Week,
    #[serde(rename = "30d")]
    Month,
}

impl Range {
    pub fn buckets(self) -> (i64, i64) {
        match self {
            Range::Day => (15 * 60, 96),
            Range::Week => (2 * 60 * 60, 84),
            Range::Month => (8 * 60 * 60, 90),
        }
    }
}

#[laravel::query]
pub struct IndexQuery {
    tag: Option<String>,
    group: Option<String>,
    environment: Option<String>,
}

#[laravel::query]
pub struct ShowQuery {
    range: Option<Range>,
}

#[derive(Serialize)]
struct MonitorSummary {
    id: Uuid,
    name: String,
    kind: ProbeKind,
    target: Option<String>,
    status: MonitorStatus,
    paused: bool,
    maintenance: bool,
    last_checked_at: Option<Timestamp>,
    status_changed_at: Option<Timestamp>,
    interval_seconds: i32,
    checks: i64,
    failures: i64,
    uptime: Option<f64>,
    avg_response_ms: Option<i64>,
    buckets: Vec<Bucket>,
    tags: Vec<Tag>,
    group: Option<MonitorGroup>,
    environment: Option<MonitorEnvironment>,
}

/// A run of monitors the overview shows together: one group, or the monitors in none.
#[derive(Serialize)]
struct Section {
    group: Option<MonitorGroup>,
    status: DisplayStatus,
    monitor_ids: Vec<Uuid>,
}

#[laravel::auth::page(home)]
pub async fn index(Query(query): Query<IndexQuery>) -> laravel::Result<Page> {
    // Tags no monitor wears would only filter down to an empty page...
    let tags = Tag::query().has(Tag::monitors).order_by(Tag::name.asc()).get().await?;
    let groups = MonitorGroup::query()
        .has(MonitorGroup::monitors)
        .order_by(MonitorGroup::name.asc())
        .get()
        .await?;
    let environments = MonitorEnvironment::query()
        .has(MonitorEnvironment::monitors)
        .order_by(MonitorEnvironment::name.asc())
        .get()
        .await?;

    // A filter naming something that no longer exists shows everything rather than an empty page...
    let tag = query.tag.filter(|name| tags.iter().any(|tag| &tag.name == name));
    let group = query
        .group
        .and_then(|name| groups.iter().find(|group| group.name == name));
    let environment = query
        .environment
        .and_then(|name| environments.iter().find(|environment| environment.name == name));

    let mut monitors = Monitor::query().with((Monitor::tags, Monitor::group, Monitor::environment));

    if let Some(name) = &tag {
        monitors = monitors.has_where(Monitor::tags, Tag::name.eq(name));
    }

    if let Some(group) = group {
        monitors = monitors.filter(Monitor::group_id.eq(group.id));
    }

    if let Some(environment) = environment {
        monitors = monitors.filter(Monitor::environment_id.eq(environment.id));
    }

    let monitors = monitors
        .order_by(Monitor::name.asc())
        .order_by(Monitor::id.asc())
        .get()
        .await?;
    let ids: Vec<Uuid> = monitors.iter().map(|monitor| monitor.id).collect();
    let mut history = uptime::history(&ids, BUCKET_SECONDS, BUCKETS).await?;
    let maintenance = maintenance::current().await?;
    let sections = sections(&monitors, &maintenance);
    let group = group.map(|group| group.name.clone());
    let environment = environment.map(|environment| environment.name.clone());

    let monitors: Vec<MonitorSummary> = monitors
        .into_iter()
        .map(|monitor| {
            let buckets = history.remove(&monitor.id).unwrap_or_default();

            summarize(&monitor, buckets, maintenance.covers(monitor.id))
        })
        .collect();

    Ok(inertia::render(
        "monitors/Index",
        props! {
            engine => engine::health().await?,
            monitors,
            sections,
            tags,
            tag,
            groups,
            group,
            environments,
            environment,
        },
    ))
}

pub async fn show(mut monitor: Monitor, Query(query): Query<ShowQuery>) -> laravel::Result<Page> {
    monitor
        .load((Monitor::tags, Monitor::group, Monitor::environment))
        .await?;
    let range = query.range.unwrap_or_default();
    let (bucket_seconds, count) = range.buckets();

    let buckets = uptime::history(&[monitor.id], bucket_seconds, count)
        .await?
        .remove(&monitor.id)
        .unwrap_or_default();
    let results = monitor
        .check_results()
        .order_by(CheckResult::checked_at.desc())
        .order_by(CheckResult::id.desc())
        .limit(RECENT_RESULTS)
        .get()
        .await?;
    let now = laravel::now().timestamp();
    let windows: Vec<(MaintenanceWindow, Occurrence)> = maintenance::ahead()
        .await?
        .into_iter()
        .filter(|(window, _)| window.covers(monitor.id))
        .collect();
    let is_under_maintenance = windows.iter().any(|(_, next)| next.starts_at <= now);
    let maintenance: Vec<Value> = windows
        .iter()
        .map(|(window, next)| {
            json!({
                "id": window.id,
                "title": window.title,
                "starts_at": next.starts_at,
                "ends_at": next.ends_at,
                "recurrence": window.recurrence,
                "active": next.starts_at <= now,
            })
        })
        .collect();

    Ok(inertia::render(
        "monitors/Show",
        props! {
            monitor => summarize(&monitor, buckets, is_under_maintenance),
            range,
            results,
            maintenance,
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct MonitorForm {
    #[validate(required, max_length(255))]
    name: String,
    kind: ProbeKind,
    #[validate(required, between(20, 86400))]
    interval_seconds: i32,
    #[validate(required, between(1, 60))]
    timeout_seconds: i32,
    #[serde(default)]
    #[validate(between(0, 10))]
    retries: i32,

    #[validate(url, max_length(2048))]
    url: Option<String>,
    #[validate(between(100, 599))]
    expected_status: Option<u16>,
    #[validate(max_length(255))]
    keyword: Option<String>,
    #[validate(max_length(255), required_with(json_equals))]
    json_path: Option<String>,
    #[validate(max_length(255), required_with(json_path))]
    json_equals: Option<String>,
    #[validate(max_length(255))]
    host: Option<String>,
    #[validate(between(1, 65535))]
    port: Option<u16>,
    record_type: Option<DnsRecordType>,
    #[validate(max_length(255))]
    expected: Option<String>,
    #[validate(between(0, 365))]
    min_days_remaining: Option<i64>,

    #[validate(max_items(20))]
    tags: Option<Vec<TagChoice>>,
    #[validate(max_length(64))]
    group: Sometimes<Option<String>>,
    #[validate(max_length(32))]
    environment: Sometimes<Option<String>>,
    alert_all_channels: Option<bool>,
    #[validate(max_items(100))]
    notification_channel_ids: Option<Vec<Uuid>>,
}

pub async fn create() -> laravel::Result<Page> {
    Ok(inertia::render(
        "monitors/Create",
        props! {
            monitor => json!({
                "name": "",
                "kind": "http",
                "interval_seconds": 60,
                "timeout_seconds": 10,
                "retries": 0,
                "tags": [],
                "group": null,
                "environment": null,
                "alert_all_channels": true,
                "notification_channel_ids": [],
            }),
            tagOptions => Tag::query().order_by(Tag::name.asc()).get().await?,
            groupOptions => group_options().await?,
            environmentOptions => environment_options().await?,
            channels => channel_options().await?,
        },
    ))
}

pub async fn store(Valid(form): Valid<MonitorForm>) -> laravel::Result<Redirect> {
    let monitor = monitor_actions::create(form.settings()?).await?;

    toast::success("monitor_created", &monitor.name)?;

    // A new push monitor lands on its edit page, the only place that shows the heartbeat URL...
    if monitor.probe == Probe::Push {
        return Ok(redirect!(edit, &monitor));
    }

    Ok(redirect!(index))
}

pub async fn edit(mut monitor: Monitor) -> laravel::Result<Page> {
    monitor
        .load((
            Monitor::tags,
            Monitor::notification_channels,
            Monitor::group,
            Monitor::environment,
        ))
        .await?;
    let push_url = match &monitor.push_token {
        Some(token) if monitor.probe == Probe::Push => Some(route!(heartbeats::store, token)?),
        _ => None,
    };

    Ok(inertia::render(
        "monitors/Edit",
        props! {
            monitor => form_values(&monitor),
            paused => monitor.paused,
            pushUrl => push_url,
            tagOptions => Tag::query().order_by(Tag::name.asc()).get().await?,
            groupOptions => group_options().await?,
            environmentOptions => environment_options().await?,
            channels => channel_options().await?,
        },
    ))
}

pub async fn update(monitor: Monitor, Valid(form): Valid<MonitorForm>) -> laravel::Result<Redirect> {
    let monitor = monitor_actions::update(monitor, form.settings()?).await?;

    toast::success("monitor_updated", &monitor.name)?;

    Ok(redirect!(index))
}

pub async fn destroy(monitor: Monitor) -> laravel::Result<Redirect> {
    toast::success("monitor_deleted", &monitor.name)?;
    monitor_actions::delete(monitor).await?;

    Ok(redirect!(index))
}

impl MonitorForm {
    fn probe(&self) -> laravel::Result<Probe> {
        if self.timeout_seconds >= self.interval_seconds {
            invalid!(timeout_seconds => "The timeout must be shorter than the interval.");
        }

        let probe = match self.kind {
            ProbeKind::Http => Probe::Http {
                url: self.required_url()?,
                expected_status: self.expected_status,
                keyword: self.keyword.clone(),
                json: self
                    .json_path
                    .clone()
                    .zip(self.json_equals.clone())
                    .map(|(path, equals)| JsonAssertion { path, equals }),
            },
            ProbeKind::Tcp => {
                let Some(port) = self.port else {
                    invalid!(port => "The port field is required.");
                };

                Probe::Tcp {
                    host: self.required_host()?,
                    port,
                }
            }
            ProbeKind::Ping => Probe::Ping {
                host: self.required_host()?,
            },
            ProbeKind::Dns => {
                let Some(record_type) = self.record_type else {
                    invalid!(record_type => "The record type field is required.");
                };

                Probe::Dns {
                    hostname: self.required_host()?,
                    record_type,
                    expected: self.expected.clone(),
                }
            }
            ProbeKind::Certificate => Probe::Certificate {
                host: self.required_host()?,
                port: self.port.unwrap_or(443),
                min_days_remaining: self.min_days_remaining.unwrap_or(14),
            },
            ProbeKind::Push => Probe::Push,
        };

        Ok(probe)
    }

    fn required_url(&self) -> laravel::Result<String> {
        match &self.url {
            Some(url) => Ok(url.clone()),
            None => invalid!(url => "The URL field is required."),
        }
    }

    fn required_host(&self) -> laravel::Result<String> {
        match &self.host {
            Some(host) => Ok(host.clone()),
            None => invalid!(host => "The host field is required."),
        }
    }

    fn settings(&self) -> laravel::Result<MonitorSettings> {
        Ok(MonitorSettings {
            name: self.name.clone(),
            probe: self.probe()?,
            interval_seconds: self.interval_seconds,
            timeout_seconds: self.timeout_seconds,
            retries: self.retries,
            tags: self.tags.clone(),
            group: self.group.present().cloned(),
            environment: self.environment.present().cloned(),
            alert_all_channels: self.alert_all_channels,
            notification_channel_ids: self.notification_channel_ids.clone(),
        })
    }
}

fn form_values(monitor: &Monitor) -> Value {
    let mut values = json!({
        "id": monitor.id,
        "name": monitor.name,
        "kind": monitor.probe.kind(),
        "interval_seconds": monitor.interval_seconds,
        "timeout_seconds": monitor.timeout_seconds,
        "retries": monitor.retries,
        "tags": Tag::sorted(&monitor.tags),
        "group": monitor.group.as_ref().map(|group| &group.name),
        "environment": monitor.environment.as_ref().map(|environment| &environment.name),
        "alert_all_channels": monitor.alert_all_channels,
        "notification_channel_ids": monitor
            .notification_channels
            .iter()
            .map(|channel| channel.id)
            .collect::<Vec<_>>(),
    });

    let probe = match &monitor.probe {
        Probe::Http {
            url,
            expected_status,
            keyword,
            json,
        } => json!({
            "url": url,
            "expected_status": expected_status,
            "keyword": keyword,
            "json_path": json.as_ref().map(|assertion| &assertion.path),
            "json_equals": json.as_ref().map(|assertion| &assertion.equals),
        }),
        Probe::Tcp { host, port } => json!({ "host": host, "port": port }),
        Probe::Ping { host } => json!({ "host": host }),
        Probe::Dns {
            hostname,
            record_type,
            expected,
        } => {
            json!({ "host": hostname, "record_type": record_type, "expected": expected })
        }
        Probe::Certificate {
            host,
            port,
            min_days_remaining,
        } => {
            json!({ "host": host, "port": port, "min_days_remaining": min_days_remaining })
        }
        Probe::Push => json!({}),
    };

    if let (Some(values), Value::Object(probe)) = (values.as_object_mut(), probe) {
        values.extend(probe);
    }

    values
}

fn summarize(monitor: &Monitor, buckets: Vec<Bucket>, is_under_maintenance: bool) -> MonitorSummary {
    let totals = uptime::totals(&buckets);

    MonitorSummary {
        id: monitor.id,
        name: monitor.name.clone(),
        kind: monitor.probe.kind(),
        target: monitor.probe.target(),
        status: monitor.status,
        paused: monitor.paused,
        maintenance: is_under_maintenance,
        last_checked_at: monitor.last_checked_at,
        status_changed_at: monitor.status_changed_at,
        interval_seconds: monitor.interval_seconds,
        checks: totals.checks,
        failures: totals.failures,
        uptime: totals.uptime,
        avg_response_ms: totals.avg_response_ms,
        buckets,
        tags: Tag::sorted(&monitor.tags),
        group: (*monitor.group).clone(),
        environment: (*monitor.environment).clone(),
    }
}

// Groups follow each other by name and monitors outside any group come last, each run in the name order it was loaded in...
fn sections(monitors: &[Monitor], maintenance: &Maintenance) -> Vec<Section> {
    let mut ordered: Vec<&Monitor> = monitors.iter().collect();
    ordered.sort_by_key(|monitor| {
        let group = monitor.group.as_ref();

        (group.is_none(), group.map(|group| group.name.to_lowercase()))
    });

    let mut sections: Vec<(Option<MonitorGroup>, Vec<&Monitor>)> = Vec::new();

    for monitor in ordered {
        match sections.last_mut() {
            Some((group, members)) if group.as_ref().map(|group| group.id) == monitor.group_id => members.push(monitor),
            _ => sections.push(((*monitor.group).clone(), vec![monitor])),
        }
    }

    sections
        .into_iter()
        .map(|(group, members)| Section {
            group,
            status: groups::status(
                members
                    .iter()
                    .map(|monitor| monitor.display_status(maintenance.covers(monitor.id))),
            ),
            monitor_ids: members.iter().map(|monitor| monitor.id).collect(),
        })
        .collect()
}

async fn group_options() -> laravel::Result<Vec<MonitorGroup>> {
    MonitorGroup::query().order_by(MonitorGroup::name.asc()).get().await
}

async fn environment_options() -> laravel::Result<Vec<MonitorEnvironment>> {
    MonitorEnvironment::query()
        .order_by(MonitorEnvironment::name.asc())
        .get()
        .await
}

async fn channel_options() -> laravel::Result<Vec<NotificationChannel>> {
    NotificationChannel::query()
        .order_by(NotificationChannel::name.asc())
        .order_by(NotificationChannel::id.asc())
        .get()
        .await
}
