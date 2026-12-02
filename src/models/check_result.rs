use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::Monitor;

#[model]
pub struct CheckResult {
    pub id: Uuid,
    pub monitor_id: Uuid,
    pub up: bool,
    pub response_time_ms: Option<i32>,
    pub message: Option<String>,
    /// What a failed HTTP check got back: the status line and the start of the body.
    pub response: Option<String>,
    pub checked_at: Timestamp,

    #[belongs_to]
    pub monitor: BelongsTo<Monitor>,
}

#[factory(CheckResult)]
pub struct CheckResultFactory;

impl CheckResultFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<CheckResult> {
        create!(CheckResult {
            monitor: Monitor::factory(),
            up: true,
            response_time_ms: 120,
            checked_at: laravel::now(),
        })
    }
}
