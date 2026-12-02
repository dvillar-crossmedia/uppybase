use std::collections::HashMap;

use laravel::cache;
use laravel::model::{BelongsToMany, Faker, HasMany, IntoCreate, Joined, create, factory, join_row, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Announcement, Monitor};

const CUSTOM_DOMAINS_KEY: &str = "status-page-custom-domains";

/// A public page that shows the state of a chosen set of monitors to people outside the team.
#[model]
pub struct StatusPage {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    #[default]
    pub published: bool,
    pub custom_domain: Option<String>,
    /// An image shown next to the page's name, loaded by the visitor from wherever it is hosted.
    pub logo_url: Option<String>,
    #[default]
    pub theme: PageTheme,
    pub footer_text: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub monitors: BelongsToMany<Monitor, PagePlacement>,
    #[has_many]
    pub announcements: HasMany<Announcement>,
}

/// Where a monitor sits on a status page.
#[join_row(table = "monitor_status_page")]
pub struct PagePlacement {
    #[default]
    pub position: i32,
}

/// Which colours visitors get: their own preference, or one the page insists on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PageTheme {
    #[default]
    Auto,
    Light,
    Dark,
}

impl StatusPage {
    /// The page's monitors with their group, as placed and by name where placements tie.
    pub async fn placed_monitors(&self) -> laravel::Result<Vec<Joined<Monitor, PagePlacement>>> {
        self.monitors()
            .joined()
            .query(|monitors| {
                monitors
                    .with(Monitor::group)
                    .order_by(PagePlacement::position.asc())
                    .order_by(Monitor::name.asc())
                    .order_by(Monitor::id.asc())
            })
            .get()
            .await
    }

    pub fn cache_key(&self) -> String {
        format!("status-page:{}", self.id)
    }

    /// Every custom domain, with the slug of its page while that page is published. Each request
    /// for a host other than the app's own reads this, so it is cached until a page changes.
    pub async fn custom_domains() -> laravel::Result<HashMap<String, Option<String>>> {
        cache::remember(CUSTOM_DOMAINS_KEY, 10.minutes(), async || {
            let pages = StatusPage::query()
                .filter(StatusPage::custom_domain.is_not_null())
                .get()
                .await?;

            Ok(pages
                .into_iter()
                .filter_map(|page| Some((page.custom_domain?, page.published.then_some(page.slug))))
                .collect())
        })
        .await
    }

    pub async fn forget_custom_domains() -> laravel::Result<()> {
        cache::forget(CUSTOM_DOMAINS_KEY).await?;

        Ok(())
    }
}

#[factory(StatusPage)]
pub struct StatusPageFactory;

impl StatusPageFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<StatusPage> {
        create!(StatusPage {
            name: fake.name(),
            slug: laravel::str::random(12).to_lowercase(),
        })
    }

    pub fn unpublished(self) -> Self {
        self.state(|page, _| page.published(false))
    }
}
