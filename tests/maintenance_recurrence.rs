use app::models::{DayOfWeek, Frequency, Occurrence, Recurrence};
use laravel::time::{Timestamp, civil};
use serde_json::json;

fn recurrence(frequency: Frequency, start_time: &str, duration_minutes: i32, timezone: &str) -> Recurrence {
    Recurrence {
        frequency,
        start_time: start_time.parse().unwrap(),
        duration_minutes,
        timezone: timezone.into(),
        until: None,
    }
}

fn at(timestamp: &str) -> Timestamp {
    timestamp.parse().unwrap()
}

fn occurrence(starts_at: &str, ends_at: &str) -> Option<Occurrence> {
    Some(Occurrence {
        starts_at: at(starts_at),
        ends_at: at(ends_at),
    })
}

#[test]
fn a_daily_window_comes_back_every_day() {
    let nightly = recurrence(Frequency::Daily, "02:00", 60, "UTC");

    assert_eq!(
        nightly.next_after(at("2027-01-05T01:00:00Z")),
        occurrence("2027-01-05T02:00:00Z", "2027-01-05T03:00:00Z")
    );
    assert_eq!(
        nightly.next_after(at("2027-01-05T02:30:00Z")),
        occurrence("2027-01-05T02:00:00Z", "2027-01-05T03:00:00Z")
    );
    assert_eq!(
        nightly.next_after(at("2027-01-05T03:00:00Z")),
        occurrence("2027-01-06T02:00:00Z", "2027-01-06T03:00:00Z")
    );
    assert_eq!(
        nightly.last_before(at("2027-01-05T02:30:00Z")),
        occurrence("2027-01-04T02:00:00Z", "2027-01-04T03:00:00Z")
    );
}

#[test]
fn a_window_can_span_midnight() {
    let backup = recurrence(Frequency::Daily, "23:30", 90, "UTC");

    assert_eq!(
        backup.next_after(at("2027-01-06T00:15:00Z")),
        occurrence("2027-01-05T23:30:00Z", "2027-01-06T01:00:00Z")
    );
    assert_eq!(
        backup.next_after(at("2027-01-06T01:00:00Z")),
        occurrence("2027-01-06T23:30:00Z", "2027-01-07T01:00:00Z")
    );
}

#[test]
fn a_weekly_window_falls_on_its_weekdays_only() {
    let weekly = recurrence(
        Frequency::Weekly {
            weekdays: vec![DayOfWeek::Thursday, DayOfWeek::Tuesday],
        },
        "02:00",
        60,
        "UTC",
    );

    // 2027-01-06 is a Wednesday...
    assert_eq!(
        weekly.next_after(at("2027-01-06T12:00:00Z")),
        occurrence("2027-01-07T02:00:00Z", "2027-01-07T03:00:00Z")
    );
    assert_eq!(
        weekly.next_after(at("2027-01-07T04:00:00Z")),
        occurrence("2027-01-12T02:00:00Z", "2027-01-12T03:00:00Z")
    );
    assert_eq!(weekly.occurrence_on(civil::date(2027, 1, 6)), None);
    assert_eq!(
        weekly.last_before(at("2027-01-11T00:00:00Z")),
        occurrence("2027-01-07T02:00:00Z", "2027-01-07T03:00:00Z")
    );
}

#[test]
fn a_weekly_window_on_sunday_night_reaches_into_monday() {
    let weekly = recurrence(
        Frequency::Weekly {
            weekdays: vec![DayOfWeek::Sunday],
        },
        "22:00",
        240,
        "UTC",
    );

    // 2027-01-11 is a Monday...
    assert_eq!(
        weekly.next_after(at("2027-01-11T01:00:00Z")),
        occurrence("2027-01-10T22:00:00Z", "2027-01-11T02:00:00Z")
    );
}

#[test]
fn a_monthly_window_keeps_its_day() {
    let monthly = recurrence(Frequency::Monthly { day_of_month: 15 }, "04:00", 30, "UTC");

    assert_eq!(
        monthly.next_after(at("2027-01-15T05:00:00Z")),
        occurrence("2027-02-15T04:00:00Z", "2027-02-15T04:30:00Z")
    );
}

#[test]
fn a_monthly_window_falls_on_the_last_day_of_shorter_months() {
    let monthly = recurrence(Frequency::Monthly { day_of_month: 31 }, "04:00", 30, "UTC");

    assert_eq!(
        monthly.next_after(at("2027-02-01T00:00:00Z")),
        occurrence("2027-02-28T04:00:00Z", "2027-02-28T04:30:00Z")
    );
    assert_eq!(
        monthly.next_after(at("2028-02-01T00:00:00Z")),
        occurrence("2028-02-29T04:00:00Z", "2028-02-29T04:30:00Z")
    );
    assert_eq!(
        monthly.next_after(at("2027-04-01T00:00:00Z")),
        occurrence("2027-04-30T04:00:00Z", "2027-04-30T04:30:00Z")
    );
    assert_eq!(
        monthly.next_after(at("2027-05-01T00:00:00Z")),
        occurrence("2027-05-31T04:00:00Z", "2027-05-31T04:30:00Z")
    );
    assert_eq!(monthly.occurrence_on(civil::date(2027, 5, 30)), None);
}

#[test]
fn a_window_keeps_its_local_time_across_daylight_saving_changes() {
    let nightly = recurrence(Frequency::Daily, "09:00", 60, "America/New_York");

    assert_eq!(
        nightly.occurrence_on(civil::date(2027, 3, 13)),
        occurrence("2027-03-13T14:00:00Z", "2027-03-13T15:00:00Z")
    );
    assert_eq!(
        nightly.occurrence_on(civil::date(2027, 3, 15)),
        occurrence("2027-03-15T13:00:00Z", "2027-03-15T14:00:00Z")
    );
}

#[test]
fn a_start_time_the_clocks_skip_or_repeat_still_happens_once() {
    let nightly = recurrence(Frequency::Daily, "02:30", 60, "Europe/Amsterdam");

    // On 2027-03-28 clocks jump from 02:00 to 03:00, so the window starts at 03:30 local time...
    assert_eq!(
        nightly.occurrence_on(civil::date(2027, 3, 27)),
        occurrence("2027-03-27T01:30:00Z", "2027-03-27T02:30:00Z")
    );
    assert_eq!(
        nightly.occurrence_on(civil::date(2027, 3, 28)),
        occurrence("2027-03-28T01:30:00Z", "2027-03-28T02:30:00Z")
    );
    assert_eq!(
        nightly.occurrence_on(civil::date(2027, 3, 29)),
        occurrence("2027-03-29T00:30:00Z", "2027-03-29T01:30:00Z")
    );

    // On 2027-10-31 clocks fall back from 03:00 to 02:00, and the window takes the first 02:30...
    assert_eq!(
        nightly.occurrence_on(civil::date(2027, 10, 31)),
        occurrence("2027-10-31T00:30:00Z", "2027-10-31T01:30:00Z")
    );
    assert_eq!(
        nightly.next_after(at("2027-10-31T01:30:00Z")),
        occurrence("2027-11-01T01:30:00Z", "2027-11-01T02:30:00Z")
    );
}

#[test]
fn the_local_date_decides_the_weekday() {
    let weekly = recurrence(
        Frequency::Weekly {
            weekdays: vec![DayOfWeek::Monday],
        },
        "01:00",
        60,
        "Asia/Tokyo",
    );

    // 01:00 on Monday in Tokyo is still Sunday in UTC...
    assert_eq!(
        weekly.next_after(at("2027-01-09T00:00:00Z")),
        occurrence("2027-01-10T16:00:00Z", "2027-01-10T17:00:00Z")
    );
}

#[test]
fn a_series_stops_after_its_end_date() {
    let mut nightly = recurrence(Frequency::Daily, "23:00", 120, "UTC");
    nightly.until = Some(civil::date(2027, 1, 10));

    assert_eq!(
        nightly.next_after(at("2027-01-10T12:00:00Z")),
        occurrence("2027-01-10T23:00:00Z", "2027-01-11T01:00:00Z")
    );
    assert_eq!(
        nightly.next_after(at("2027-01-11T00:30:00Z")),
        occurrence("2027-01-10T23:00:00Z", "2027-01-11T01:00:00Z")
    );
    assert_eq!(nightly.next_after(at("2027-01-11T01:00:00Z")), None);
    assert_eq!(
        nightly.last_before(at("2027-03-01T00:00:00Z")),
        occurrence("2027-01-10T23:00:00Z", "2027-01-11T01:00:00Z")
    );
}

#[test]
fn a_recurrence_is_stored_as_tagged_json() {
    let mut weekly = recurrence(
        Frequency::Weekly {
            weekdays: vec![DayOfWeek::Tuesday, DayOfWeek::Thursday],
        },
        "02:00",
        60,
        "Europe/Amsterdam",
    );
    weekly.until = Some(civil::date(2027, 6, 30));

    let stored = serde_json::to_value(&weekly).unwrap();

    assert_eq!(
        stored,
        json!({
            "frequency": "weekly",
            "weekdays": ["tuesday", "thursday"],
            "start_time": "02:00",
            "duration_minutes": 60,
            "timezone": "Europe/Amsterdam",
            "until": "2027-06-30",
        })
    );
    assert_eq!(serde_json::from_value::<Recurrence>(stored).unwrap(), weekly);
}
