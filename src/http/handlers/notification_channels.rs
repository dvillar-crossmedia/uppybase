use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::http::toast;
use crate::models::{ChannelConfig, ChannelKind, NotificationChannel};

#[laravel::input]
#[validate(authenticated)]
pub struct ChannelForm {
    #[validate(required, max_length(255))]
    name: String,
    kind: ChannelKind,
    #[serde(default)]
    enabled: bool,

    #[validate(email, max_length(255))]
    to: Option<String>,
    #[validate(url, max_length(2048))]
    webhook_url: Option<String>,
    #[validate(url, max_length(2048))]
    url: Option<String>,
    #[validate(max_length(255))]
    bot_token: Option<String>,
    #[validate(max_length(255))]
    chat_id: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let channels = NotificationChannel::query()
        .order_by(NotificationChannel::name.asc())
        .order_by(NotificationChannel::id.asc())
        .get()
        .await?;

    Ok(inertia::render("notifications/Index", props! { channels }))
}

pub async fn create() -> Page {
    inertia::render(
        "notifications/Create",
        props! { channel => json!({ "name": "", "kind": "slack", "enabled": true }) },
    )
}

pub async fn store(Valid(form): Valid<ChannelForm>) -> laravel::Result<Redirect> {
    let config = form.config()?;

    create!(NotificationChannel {
        name: &form.name,
        kind: form.kind,
        config,
        enabled: form.enabled,
    })
    .await?;

    toast::success("channel_created", &form.name)?;

    Ok(redirect!(index))
}

pub async fn edit(channel: NotificationChannel) -> Page {
    inertia::render("notifications/Edit", props! { channel => form_values(&channel) })
}

pub async fn update(mut channel: NotificationChannel, Valid(form): Valid<ChannelForm>) -> laravel::Result<Redirect> {
    let config = form.config()?;

    update!(channel {
        name: &form.name,
        kind: form.kind,
        config,
        enabled: form.enabled,
    })
    .await?;

    toast::success("channel_updated", &form.name)?;

    Ok(redirect!(index))
}

pub async fn destroy(channel: NotificationChannel) -> laravel::Result<Redirect> {
    toast::success("channel_deleted", &channel.name)?;
    channel.delete().await?;

    Ok(redirect!(index))
}

impl ChannelForm {
    fn config(&self) -> laravel::Result<ChannelConfig> {
        let config = match self.kind {
            ChannelKind::Email => {
                let Some(to) = self.to.clone() else {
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
                let Some(bot_token) = self.bot_token.clone() else {
                    invalid!(bot_token => "The bot token field is required.");
                };
                let Some(chat_id) = self.chat_id.clone() else {
                    invalid!(chat_id => "The chat ID field is required.");
                };

                ChannelConfig::Telegram { bot_token, chat_id }
            }
            ChannelKind::Webhook => {
                let Some(url) = self.url.clone() else {
                    invalid!(url => "The URL field is required.");
                };

                ChannelConfig::Webhook { url }
            }
        };

        Ok(config)
    }

    fn required_webhook_url(&self) -> laravel::Result<String> {
        match &self.webhook_url {
            Some(url) => Ok(url.clone()),
            None => invalid!(webhook_url => "The webhook URL field is required."),
        }
    }
}

// The edit form is the one place that sends a channel's secrets back to the browser, so they can be changed...
fn form_values(channel: &NotificationChannel) -> Value {
    let mut values = json!({
        "id": channel.id,
        "name": channel.name,
        "kind": channel.kind,
        "enabled": channel.enabled,
    });

    if let (Some(values), Ok(Value::Object(mut config))) =
        (values.as_object_mut(), serde_json::to_value(&*channel.config))
    {
        config.remove("type");
        values.extend(config);
    }

    values
}
