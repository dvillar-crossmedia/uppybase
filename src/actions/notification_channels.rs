use laravel::model::{create, update};
use laravel::validation::invalid;

use crate::models::{ChannelConfig, ChannelKind, NotificationChannel};

/// Everything a person or API client chooses about a channel.
pub struct ChannelSettings {
    pub name: String,
    pub kind: ChannelKind,
    /// `None` enables a new channel and keeps an existing channel as it is.
    pub enabled: Option<bool>,
    /// `None` keeps an existing channel's destination, so its secrets need not be sent again.
    pub destination: Option<Destination>,
}

/// Where a channel delivers. Which fields count depends on the channel's kind.
#[derive(Default)]
pub struct Destination {
    pub to: Option<String>,
    pub webhook_url: Option<String>,
    pub url: Option<String>,
    pub bot_token: Option<String>,
    pub chat_id: Option<String>,
    pub topic: Option<String>,
    pub access_token: Option<String>,
    pub routing_key: Option<String>,
}

pub async fn create(settings: ChannelSettings) -> laravel::Result<NotificationChannel> {
    let config = settings.destination.unwrap_or_default().config(settings.kind)?;

    create!(NotificationChannel {
        name: settings.name,
        kind: settings.kind,
        config,
        enabled: settings.enabled.unwrap_or(true),
    })
    .await
}

pub async fn update(
    mut channel: NotificationChannel,
    settings: ChannelSettings,
) -> laravel::Result<NotificationChannel> {
    let config = match settings.destination {
        None if settings.kind == channel.kind => (*channel.config).clone(),
        destination => destination.unwrap_or_default().config(settings.kind)?,
    };
    let enabled = settings.enabled.unwrap_or(channel.enabled);

    update!(channel {
        name: settings.name,
        kind: settings.kind,
        config,
        enabled,
    })
    .await?;

    Ok(channel)
}

impl Destination {
    pub fn is_empty(&self) -> bool {
        [
            &self.to,
            &self.webhook_url,
            &self.url,
            &self.bot_token,
            &self.chat_id,
            &self.topic,
            &self.access_token,
            &self.routing_key,
        ]
        .iter()
        .all(|field| field.is_none())
    }

    fn config(self, kind: ChannelKind) -> laravel::Result<ChannelConfig> {
        let config = match kind {
            ChannelKind::Email => {
                let Some(to) = self.to else {
                    invalid!(to => "The email address field is required.");
                };

                ChannelConfig::Email { to }
            }
            ChannelKind::Slack => ChannelConfig::Slack {
                webhook_url: self.required_webhook_url()?,
            },
            ChannelKind::Discord => ChannelConfig::Discord {
                webhook_url: self.required_webhook_url()?,
            },
            ChannelKind::Telegram => {
                let Some(bot_token) = self.bot_token else {
                    invalid!(bot_token => "The bot token field is required.");
                };
                let Some(chat_id) = self.chat_id else {
                    invalid!(chat_id => "The chat ID field is required.");
                };

                ChannelConfig::Telegram { bot_token, chat_id }
            }
            ChannelKind::Teams => ChannelConfig::Teams {
                webhook_url: self.required_webhook_url()?,
            },
            ChannelKind::Ntfy => {
                let Some(topic) = self.topic else {
                    invalid!(topic => "The topic field is required.");
                };

                ChannelConfig::Ntfy {
                    url: self.url.unwrap_or_else(|| "https://ntfy.sh".into()),
                    topic,
                    access_token: self.access_token,
                }
            }
            ChannelKind::Pagerduty => {
                let Some(routing_key) = self.routing_key else {
                    invalid!(routing_key => "The integration key field is required.");
                };

                ChannelConfig::Pagerduty { routing_key }
            }
            ChannelKind::Webhook => {
                let Some(url) = self.url else {
                    invalid!(url => "The URL field is required.");
                };

                ChannelConfig::Webhook { url }
            }
        };

        Ok(config)
    }

    fn required_webhook_url(self) -> laravel::Result<String> {
        match self.webhook_url {
            Some(url) => Ok(url),
            None => invalid!(webhook_url => "The webhook URL field is required."),
        }
    }
}
