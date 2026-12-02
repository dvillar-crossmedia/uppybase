use laravel::event::Event;
use laravel::queue::Queueable;
use laravel::str::Uuid;

use crate::models::MonitorStatus;

/// A monitor went down or recovered. Checks that leave the status as it was dispatch nothing.
#[derive(Event, Queueable)]
pub struct MonitorStatusChanged {
    pub monitor_id: Uuid,
    pub status: MonitorStatus,
    pub incident_id: Uuid,
}
