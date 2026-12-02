use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Monitor;

#[model]
pub struct CheckResult {
    pub id: i64,
    pub monitor_id: i64,
    pub up: bool,
    pub response_time_ms: Option<i32>,
    pub message: Option<String>,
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
