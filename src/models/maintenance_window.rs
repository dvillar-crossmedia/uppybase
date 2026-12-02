use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::Monitor;

/// Planned work during which the covered monitors are not checked and show as under maintenance.
#[model]
pub struct MaintenanceWindow {
    pub id: Uuid,
    pub title: String,
    /// Shown to visitors of every status page that lists a covered monitor.
    pub description: Option<String>,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    /// Covers every monitor, including ones added after the window was planned.
    #[default]
    pub all_monitors: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub monitors: BelongsToMany<Monitor>,
}

impl MaintenanceWindow {
    pub fn is_active(&self) -> bool {
        let now = laravel::now().timestamp();

        self.starts_at <= now && now < self.ends_at
    }

    pub fn is_past(&self) -> bool {
        self.ends_at <= laravel::now().timestamp()
    }

    /// Whether the window applies to the monitor. Expects `monitors` to be loaded unless it covers all of them.
    pub fn covers(&self, monitor_id: Uuid) -> bool {
        self.all_monitors || self.monitors.iter().any(|monitor| monitor.id == monitor_id)
    }
}

#[factory(MaintenanceWindow)]
pub struct MaintenanceWindowFactory;

impl MaintenanceWindowFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<MaintenanceWindow> {
        create!(MaintenanceWindow {
            title: fake.name(),
            starts_at: laravel::now().minus(10.minutes()),
            ends_at: laravel::now().plus(1.hour()),
        })
    }

    pub fn covering_all(self) -> Self {
        self.state(|window, _| window.all_monitors(true))
    }
}
