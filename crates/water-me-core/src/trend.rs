//! Adaptive interval suggestion.
//!
//! The stored interval is the *plan*; the watering events are what actually
//! happened. When the last waterings all drifted in the same direction, the
//! plan is probably wrong for this plant and the app offers to adjust it.
//!
//! Rules (deliberately conservative, so the app does not nag):
//! - at least [`MIN_CONSECUTIVE`] consecutive waterings must deviate in the
//!   same direction,
//! - every one of them must be off by at least one day (`0` deviations are
//!   "as planned" and never trigger a suggestion),
//! - the suggestion is the current base interval plus the **commercially
//!   rounded** average deviation (`.5` rounds away from zero), clamped to at
//!   least one day.
//!
//! Same-day repeat waterings are ignored when building the gaps: a second
//! watering on the same day says nothing about the rhythm.

use serde::{Deserialize, Serialize};

/// How many waterings in a row must be early/late before the app asks.
pub const MIN_CONSECUTIVE: usize = 3;

/// Shortest gap that still counts as a regular watering interval.
pub const MIN_GAP_DAYS: i64 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrendDirection {
    /// Watered earlier than planned: the interval is too long.
    Earlier,
    /// Watered later than planned: the interval is too short.
    Later,
}

impl TrendDirection {
    pub fn as_str(self) -> &'static str {
        match self {
            TrendDirection::Earlier => "earlier",
            TrendDirection::Later => "later",
        }
    }
}

/// A concrete adjustment proposal for one plant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IntervalTrend {
    /// Number of consecutive deviating waterings the average is based on.
    pub consecutive: usize,
    pub direction: TrendDirection,
    /// Mean deviation in days (actual gap minus planned interval); negative
    /// means "watered earlier than planned".
    pub average_deviation: f64,
    /// `average_deviation` rounded commercially (half away from zero).
    pub rounded_deviation: i64,
    /// Mean gap between the waterings, rounded — this is the rhythm the user
    /// actually kept, which is what the pop-up shows.
    pub average_gap_days: u32,
    /// Base interval the plant has today.
    pub current_base_days: u32,
    /// Suggested new base interval (never below one day).
    pub suggested_base_days: u32,
}

impl IntervalTrend {
    /// Nothing to suggest when the rounding cancels out the deviation.
    pub fn is_actionable(&self) -> bool {
        self.suggested_base_days != self.current_base_days
    }
}

/// Analyse the gaps between real waterings (days between consecutive events,
/// oldest first) against the planned interval.
///
/// `planned_days` is the currently effective (climate-adjusted) length of one
/// cycle; `base_days` is the stable, user-visible base the suggestion is
/// applied to.
pub fn analyse(gaps: &[i64], planned_days: u32, base_days: u32) -> Option<IntervalTrend> {
    if planned_days == 0 || base_days == 0 {
        return None;
    }
    let planned = i64::from(planned_days);
    let recent: Vec<i64> = gaps.iter().rev().take(MIN_CONSECUTIVE).copied().collect();
    if recent.len() < MIN_CONSECUTIVE {
        return None;
    }
    let deviations: Vec<i64> = recent.iter().map(|gap| gap - planned).collect();
    let direction = if deviations.iter().all(|d| *d >= 1) {
        TrendDirection::Later
    } else if deviations.iter().all(|d| *d <= -1) {
        TrendDirection::Earlier
    } else {
        return None;
    };
    let sum: i64 = deviations.iter().sum();
    let average = sum as f64 / deviations.len() as f64;
    // `f64::round` rounds half away from zero, i.e. commercial rounding.
    let rounded = average.round() as i64;
    if rounded == 0 {
        return None;
    }
    // The deviation is measured against the *effective* (climate-adjusted)
    // cycle, but the suggestion is stored as the stable base interval, which
    // the season scales. Convert proportionally, so a December factor of
    // e.g. 2 does not turn a 5-day drift into a 5-day base change.
    let planned_f = planned as f64;
    let average_gap = planned_f + average;
    let suggested = (f64::from(base_days) * average_gap / planned_f)
        .round()
        .max(1.0);
    let trend = IntervalTrend {
        consecutive: deviations.len(),
        direction,
        average_deviation: average,
        rounded_deviation: rounded,
        average_gap_days: average_gap.round().max(1.0) as u32,
        current_base_days: base_days,
        suggested_base_days: suggested.min(f64::from(u32::MAX)) as u32,
    };
    trend.is_actionable().then_some(trend)
}

/// Days between consecutive waterings, oldest first. Same-day repeats are
/// skipped so an accidental double watering does not look like a pattern.
pub fn gaps_from_days(days: &[i64]) -> Vec<i64> {
    days.windows(2)
        .map(|w| w[1] - w[0])
        .filter(|gap| *gap >= MIN_GAP_DAYS)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_late_waterings_suggest_a_longer_interval() {
        // Planned 7, actual 9, 9 and 8 days -> average gap 8.67 -> 9 days.
        let trend = analyse(&[9, 9, 8], 7, 7).expect("suggestion");
        assert_eq!(trend.direction, TrendDirection::Later);
        assert_eq!(trend.consecutive, 3);
        assert!((trend.average_deviation - 1.667).abs() < 0.01);
        assert_eq!(trend.rounded_deviation, 2);
        assert_eq!(trend.average_gap_days, 9);
        assert_eq!(trend.suggested_base_days, 9);
    }

    #[test]
    fn three_early_waterings_suggest_a_shorter_interval() {
        let trend = analyse(&[5, 4, 5], 7, 7).expect("suggestion");
        assert_eq!(trend.direction, TrendDirection::Earlier);
        assert_eq!(trend.rounded_deviation, -2);
        assert_eq!(trend.average_gap_days, 5);
        assert_eq!(trend.suggested_base_days, 5);
    }

    #[test]
    fn seasonal_interval_is_scaled_not_added_verbatim() {
        // December: effective 15 days for a base of 7. Someone watering every
        // 10 days is 5 days early, but the base only shrinks by 5 * 7/15 = 2.
        let trend = analyse(&[10, 10, 10], 15, 7).expect("suggestion");
        assert_eq!(trend.direction, TrendDirection::Earlier);
        assert_eq!(trend.rounded_deviation, -5);
        assert_eq!(trend.average_gap_days, 10);
        assert_eq!(trend.suggested_base_days, 5);
    }

    #[test]
    fn commercial_rounding_goes_away_from_zero_at_half() {
        // 5/3 = 1.67 -> 2 and 7/3 = 2.33 -> 2.
        assert_eq!(analyse(&[9, 9, 9], 7, 7).unwrap().suggested_base_days, 9);
        assert_eq!(analyse(&[10, 10, 9], 8, 8).unwrap().suggested_base_days, 10);
        // 8/3 = 2.67 -> 3.
        assert_eq!(
            analyse(&[10, 11, 11], 8, 8).unwrap().suggested_base_days,
            11
        );
        // The helper itself rounds half away from zero (commercial rounding).
        assert_eq!(2.5_f64.round(), 3.0);
        assert_eq!((-2.5_f64).round(), -3.0);
    }

    #[test]
    fn mixed_or_planned_waterings_do_not_suggest_anything() {
        // Later, earlier, later -> no direction.
        assert!(analyse(&[9, 5, 9], 7, 7).is_none());
        // Two late waterings are not enough.
        assert!(analyse(&[9, 9], 7, 7).is_none());
        // On time -> nothing to adjust.
        assert!(analyse(&[7, 7, 7], 7, 7).is_none());
    }

    #[test]
    fn only_the_last_three_waterings_matter() {
        // Old history is contradictory, the recent three are all late.
        assert!(analyse(&[3, 12, 9, 9, 9], 7, 7).is_some());
        // The reverse: an old pattern does not count any more.
        assert!(analyse(&[9, 9, 9, 7, 7, 7], 7, 7).is_none());
    }

    #[test]
    fn suggestion_never_drops_below_one_day() {
        let trend = analyse(&[1, 1, 1], 7, 7).unwrap();
        assert_eq!(trend.suggested_base_days, 1);
    }

    #[test]
    fn same_day_repeats_are_skipped() {
        // 0-day gaps would otherwise look like massive "earlier" deviations.
        assert_eq!(gaps_from_days(&[0, 7, 14, 21, 28]), vec![7, 7, 7, 7]);
        // Two waterings on the same day are no gap at all.
        assert_eq!(gaps_from_days(&[3, 3]), Vec::<i64>::new());
    }
}
