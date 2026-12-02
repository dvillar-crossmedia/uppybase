use laravel::http::client;
use laravel::mail::{self, Message};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::http::handlers::monitors;
use crate::models::{ChannelConfig, Incident, Monitor, MonitorStatus, NotificationChannel};

/// What a channel is told, already worded so every channel says the same thing.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Alert {
    /// `monitor.down`, `monitor.up` or `test`.
    pub event: String,
    pub title: String,
    pub body: String,
    pub url: Option<String>,
    pub monitor: Option<String>,
    pub occurred_at: Timestamp,
}

impl Alert {
    pub fn for_incident(monitor: &Monitor, incident: &Incident) -> laravel::Result<Self> {
        let is_down = monitor.status == MonitorStatus::Down;
        let cause = incident.cause.as_deref().unwrap_or("No details");

        let (event, title, body) = match incident.resolved_at {
            Some(resolved_at) if !is_down => (
                "monitor.up",
                format!("{} is up again", monitor.name),
                format!("Recovered after {}.", downtime(incident.started_at, resolved_at)),
            ),
            _ => ("monitor.down", format!("{} is down", monitor.name), cause.to_string()),
        };

        Ok(Self {
            event: event.into(),
            title,
            body,
            url: Some(route!(monitors::show, monitor)?),
            monitor: Some(monitor.name.clone()),
            occurred_at: incident.resolved_at.unwrap_or(incident.started_at),
        })
    }

    pub fn test() -> Self {
        Self {
            event: "test".into(),
            title: "Test notification".into(),
            body: "If you can read this, uppybase can reach this channel.".into(),
            url: None,
            monitor: None,
            occurred_at: laravel::now().timestamp(),
        }
    }

    fn is_down(&self) -> bool {
        self.event == "monitor.down"
    }

    fn text(&self) -> String {
        let icon = if self.is_down() { "🔴" } else { "🟢" };
        let link = self.url.as_deref().map(|url| format!("\n{url}")).unwrap_or_default();

        format!("{icon} {}\n{}{link}", self.title, self.body)
    }
}

pub async fn deliver(channel: &NotificationChannel, alert: &Alert) -> laravel::Result<()> {
    match &*channel.config {
        ChannelConfig::Email { to } => {
            mail::to(to)
                .send(Message::new().subject(&alert.title).text(alert.text()))
                .await?;
        }
        ChannelConfig::Slack { webhook_url } => {
            post(webhook_url, json!({ "text": alert.text() })).await?;
        }
        ChannelConfig::Discord { webhook_url } => {
            let color = if alert.is_down() { 0xF8_71_71 } else { 0x34_D3_99 };

            post(
                webhook_url,
                json!({
                    "embeds": [{
                        "title": alert.title,
                        "description": alert.body,
                        "url": alert.url,
                        "color": color,
                        "timestamp": alert.occurred_at,
                    }],
                }),
            )
            .await?;
        }
        ChannelConfig::Telegram { bot_token, chat_id } => {
            post(
                &format!("https://api.telegram.org/bot{bot_token}/sendMessage"),
                json!({ "chat_id": chat_id, "text": alert.text() }),
            )
            .await?;
        }
        ChannelConfig::Webhook { url } => {
            post(url, json!(alert)).await?;
        }
    }

    Ok(())
}

async fn post(url: &str, body: serde_json::Value) -> laravel::Result<()> {
    client::post(url)
        .json(body)
        .timeout(10.seconds())
        .ensure_successful()
        .await?;

    Ok(())
}

fn downtime(started_at: Timestamp, resolved_at: Timestamp) -> String {
    let seconds = (resolved_at.as_second() - started_at.as_second()).max(0);

    match seconds {
        0..60 => format!("{seconds}s"),
        60..3600 => format!("{}m", seconds / 60),
        _ => format!("{}h {}m", seconds / 3600, seconds % 3600 / 60),
    }
}
