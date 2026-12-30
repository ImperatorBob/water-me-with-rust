//! Care is planned in **local calendar days**, not in 24-hour periods.
//!
//! A plant watered on Monday at 15:00 with a three-day cycle is due on
//! Thursday, all day. Comparing exact timestamps instead would keep it "not
//! due" until Thursday 15:00, so a reminder at 09:00 would miss it and only
//! report it on Friday. Every due date is therefore the start of its local
//! day; the plain comparison `due_at <= now` then has the right meaning
//! everywhere (list, widget, calendar and notifications).

use chrono::{DateTime, Duration, Local, NaiveDate, NaiveTime, TimeZone, Utc};

/// Calendar day of an instant in the device's time zone.
pub fn local_date(at: DateTime<Utc>) -> NaiveDate {
    at.with_timezone(&Local).date_naive()
}

/// First instant of a calendar day in the device's time zone.
pub fn start_of_day(date: NaiveDate) -> DateTime<Utc> {
    start_of_day_in(&Local, date)
}

/// Due date of a cycle: `days` calendar days after `last`, at local midnight.
pub fn due_after(last: DateTime<Utc>, days: u32) -> DateTime<Utc> {
    start_of_day(local_date(last) + Duration::days(i64::from(days)))
}

/// Full calendar days since the due day; 0 on the due day itself.
pub fn days_overdue(due_at: DateTime<Utc>, now: DateTime<Utc>) -> i64 {
    (local_date(now) - local_date(due_at)).num_days().max(0)
}

fn start_of_day_in<Tz: TimeZone>(tz: &Tz, date: NaiveDate) -> DateTime<Utc> {
    let midnight = date.and_time(NaiveTime::MIN);
    // Some zones switch to daylight saving time at midnight, so 00:00 does not
    // exist on that day; the day then starts at the first valid hour.
    (0..=3)
        .find_map(|hour| {
            tz.from_local_datetime(&(midnight + Duration::hours(hour)))
                .earliest()
        })
        .map(|at| at.with_timezone(&Utc))
        .unwrap_or_else(|| midnight.and_utc())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::FixedOffset;

    fn day(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 3, day).unwrap()
    }

    #[test]
    fn days_start_at_midnight_of_the_given_zone() {
        let east = FixedOffset::east_opt(2 * 3600).unwrap();
        let west = FixedOffset::west_opt(5 * 3600).unwrap();
        assert_eq!(
            start_of_day_in(&east, day(10)),
            Utc.with_ymd_and_hms(2026, 3, 9, 22, 0, 0).unwrap()
        );
        assert_eq!(
            start_of_day_in(&west, day(10)),
            Utc.with_ymd_and_hms(2026, 3, 10, 5, 0, 0).unwrap()
        );
    }

    #[test]
    fn cycles_count_calendar_days_even_across_daylight_saving_changes() {
        // Covers the European switch on 2026-03-29 when run in such a zone.
        for start in 25..=30 {
            let last = start_of_day(day(start)) + Duration::hours(15);
            let due = due_after(last, 1);
            assert_eq!(local_date(due), day(start + 1));
            assert_eq!(due, start_of_day(day(start + 1)));
            assert_eq!(days_overdue(due, due), 0);
            assert_eq!(days_overdue(due, due_after(due, 1)), 1);
            assert_eq!(days_overdue(due, last), 0, "never negative");
        }
    }
}
