use laravel::crypt::Encrypted;
use laravel::db;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[model]
pub struct NotificationChannel {
    pub id: Uuid,
    pub name: String,
    pub kind: ChannelKind,
    /// Holds webhook URLs and bot tokens, so it is encrypted at rest and never serialized.
    #[serde(skip)]
    pub config: Encrypted<ChannelConfig>,
    #[default]
    pub enabled: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ChannelKind {
    Email,
    Slack,
    Discord,
    Telegram,
    Webhook,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, db::Json)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ChannelConfig {
    Email { to: String },
    Slack { webhook_url: String },
    Discord { webhook_url: String },
    Telegram { bot_token: String, chat_id: String },
    Webhook { url: String },
}

impl ChannelConfig {
    pub fn kind(&self) -> ChannelKind {
        match self {
            ChannelConfig::Email { .. } => ChannelKind::Email,
            ChannelConfig::Slack { .. } => ChannelKind::Slack,
            ChannelConfig::Discord { .. } => ChannelKind::Discord,
            ChannelConfig::Telegram { .. } => ChannelKind::Telegram,
            ChannelConfig::Webhook { .. } => ChannelKind::Webhook,
        }
    }
}

#[factory(NotificationChannel)]
pub struct NotificationChannelFactory;

impl NotificationChannelFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<NotificationChannel> {
        let config = ChannelConfig::Webhook {
            url: "https://hooks.example.com/alerts".into(),
        };

        create!(NotificationChannel {
            name: fake.name(),
            kind: config.kind(),
            config,
        })
    }

    pub fn sending_to(self, config: ChannelConfig) -> Self {
        self.state(move |channel, _| channel.kind(config.kind()).config(config.clone()))
    }

    pub fn disabled(self) -> Self {
        self.state(|channel, _| channel.enabled(false))
    }
}
