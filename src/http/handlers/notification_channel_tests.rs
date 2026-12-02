use laravel::prelude::*;

use crate::actions::alerts::{self, Alert};
use crate::http::toast;
use crate::models::NotificationChannel;

pub async fn store(channel: NotificationChannel) -> laravel::Result<Redirect> {
    match alerts::deliver(&channel, &Alert::test()).await {
        Ok(()) => toast::success("channel_test_sent", &channel.name)?,
        Err(error) => toast::error("channel_test_failed", &channel.name, error)?,
    }

    Ok(Redirect::back())
}
