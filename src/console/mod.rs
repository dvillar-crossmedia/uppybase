mod inspire;

use laravel::schedule::{self, Schedule};

use crate::actions::monitors;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();

    schedule
        .call(monitors::dispatch_due)
        .name("dispatch-due-checks")
        .every_five_seconds()
        .without_overlapping();
}
