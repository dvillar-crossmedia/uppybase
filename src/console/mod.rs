mod inspire;
mod rebuild_rollups;

use laravel::schedule::{self, Schedule};

use crate::actions::{monitors, retention};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();

    schedule
        .call(monitors::dispatch_due)
        .name("dispatch-due-checks")
        .every_five_seconds()
        .without_overlapping();

    schedule
        .call(retention::prune)
        .name("prune-check-history")
        .hourly()
        .without_overlapping();
}
