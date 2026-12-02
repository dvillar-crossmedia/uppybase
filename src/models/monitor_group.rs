use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::str::Uuid;

use crate::models::Monitor;

/// Everything of one customer, project or product. A monitor sits in at most one group, and groups don't nest.
#[model]
pub struct MonitorGroup {
    pub id: Uuid,
    pub name: String,

    #[has_many(foreign_key = "group_id")]
    pub monitors: HasMany<Monitor>,
}

#[factory(MonitorGroup)]
pub struct MonitorGroupFactory;

impl MonitorGroupFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<MonitorGroup> {
        create!(MonitorGroup {
            name: laravel::str::random(12).to_lowercase(),
        })
    }
}
