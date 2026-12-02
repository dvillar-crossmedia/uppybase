use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::Monitor;

/// A public page that shows the state of a chosen set of monitors to people outside the team.
#[model]
pub struct StatusPage {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    #[default]
    pub published: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub monitors: BelongsToMany<Monitor>,
}

impl StatusPage {
    pub fn cache_key(&self) -> String {
        format!("status-page:{}", self.id)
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
