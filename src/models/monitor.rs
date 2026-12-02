use laravel::db;
use laravel::model::{BelongsTo, BelongsToMany, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{CheckResult, Incident, MonitorEnvironment, MonitorGroup, NotificationChannel, Tag};

#[model]
pub struct Monitor {
    pub id: Uuid,
    pub name: String,
    pub probe: Probe,
    #[default]
    pub interval_seconds: i32,
    #[default]
    pub timeout_seconds: i32,
    /// Failed checks tolerated before the monitor is marked down.
    #[default]
    pub retries: i32,
    #[default]
    pub paused: bool,
    #[default]
    pub status: MonitorStatus,
    #[default]
    pub consecutive_failures: i32,
    #[serde(skip)]
    pub push_token: Option<String>,
    pub next_check_at: Timestamp,
    pub last_checked_at: Option<Timestamp>,
    pub status_changed_at: Option<Timestamp>,
    /// When false, only the channels in `notification_channels` are alerted.
    #[default]
    pub alert_all_channels: bool,
    pub group_id: Option<Uuid>,
    pub environment_id: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub check_results: HasMany<CheckResult>,
    #[has_many]
    pub incidents: HasMany<Incident>,
    #[belongs_to_many]
    pub tags: BelongsToMany<Tag>,
    #[belongs_to_many]
    pub notification_channels: BelongsToMany<NotificationChannel>,
    #[belongs_to]
    pub group: BelongsTo<Option<MonitorGroup>>,
    #[belongs_to]
    pub environment: BelongsTo<Option<MonitorEnvironment>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MonitorStatus {
    Pending,
    Up,
    Down,
}

/// How a monitor reads on the dashboard, ordered from least to most alarming.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DisplayStatus {
    Paused,
    Pending,
    Up,
    Maintenance,
    Down,
}

impl Monitor {
    /// A paused monitor reads as paused, and one under maintenance as such, whatever it last reported.
    pub fn display_status(&self, is_under_maintenance: bool) -> DisplayStatus {
        if self.paused {
            return DisplayStatus::Paused;
        }

        if is_under_maintenance {
            return DisplayStatus::Maintenance;
        }

        match self.status {
            MonitorStatus::Pending => DisplayStatus::Pending,
            MonitorStatus::Up => DisplayStatus::Up,
            MonitorStatus::Down => DisplayStatus::Down,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, db::Json)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Probe {
    Http {
        url: String,
        #[serde(default)]
        expected_status: Option<u16>,
        #[serde(default)]
        keyword: Option<String>,
        #[serde(default)]
        json: Option<JsonAssertion>,
    },
    Tcp {
        host: String,
        port: u16,
    },
    Ping {
        host: String,
    },
    Dns {
        hostname: String,
        record_type: DnsRecordType,
        #[serde(default)]
        expected: Option<String>,
    },
    /// Down when the TLS certificate is invalid or expires within `min_days_remaining`.
    Certificate {
        host: String,
        port: u16,
        min_days_remaining: i64,
    },
    /// The monitored service reports in itself; silence past the deadline counts as down.
    Push,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ProbeKind {
    Http,
    Tcp,
    Ping,
    Dns,
    Certificate,
    Push,
}

impl Probe {
    pub fn kind(&self) -> ProbeKind {
        match self {
            Probe::Http { .. } => ProbeKind::Http,
            Probe::Tcp { .. } => ProbeKind::Tcp,
            Probe::Ping { .. } => ProbeKind::Ping,
            Probe::Dns { .. } => ProbeKind::Dns,
            Probe::Certificate { .. } => ProbeKind::Certificate,
            Probe::Push => ProbeKind::Push,
        }
    }

    /// What the probe points at, as shown next to the monitor's name.
    pub fn target(&self) -> Option<String> {
        match self {
            Probe::Http { url, .. } => Some(url.clone()),
            Probe::Tcp { host, port } | Probe::Certificate { host, port, .. } => Some(format!("{host}:{port}")),
            Probe::Ping { host } => Some(host.clone()),
            Probe::Dns {
                hostname, record_type, ..
            } => Some(format!("{hostname} {}", format!("{record_type:?}").to_uppercase())),
            Probe::Push => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct JsonAssertion {
    /// Dot-separated path into the response body, such as `services.database.status`.
    pub path: String,
    pub equals: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "UPPERCASE")]
pub enum DnsRecordType {
    A,
    Aaaa,
    Cname,
    Mx,
    Ns,
    Txt,
}

#[factory(Monitor)]
pub struct MonitorFactory;

impl MonitorFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Monitor> {
        let probe = Probe::Http {
            url: "https://example.com/health".into(),
            expected_status: None,
            keyword: None,
            json: None,
        };

        create!(Monitor {
            name: fake.name(),
            probe,
            next_check_at: laravel::now(),
        })
    }

    pub fn probing(self, probe: Probe) -> Self {
        self.state(move |monitor, _| monitor.probe(probe.clone()))
    }

    pub fn push(self) -> Self {
        self.state(|monitor, _| monitor.probe(Probe::Push).push_token(laravel::str::random(32)))
    }

    pub fn paused(self) -> Self {
        self.state(|monitor, _| monitor.paused(true))
    }
}
