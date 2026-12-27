use crate::models::RecurrenceRule;
use chrono::{Datelike, Duration, Months, NaiveDate, Weekday};
use std::collections::HashSet;

pub fn parse_iso_date(date: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(date, "%Y-%m-%d").ok()
}

pub fn format_iso_date(date: NaiveDate) -> String {
    date.format("%Y-%m-%d").to_string()
}

/// Computes the next occurrence date for a given recurrence rule.
pub fn next_occurrence(from_date: NaiveDate, rule: RecurrenceRule) -> Option<NaiveDate> {
    match rule {
        RecurrenceRule::None => None,
        RecurrenceRule::Daily => Some(from_date + Duration::days(1)),
        RecurrenceRule::Weekdays => {
            let mut next = from_date + Duration::days(1);
            while matches!(next.weekday(), Weekday::Sat | Weekday::Sun) {
                next += Duration::days(1);
            }
            Some(next)
        }
        RecurrenceRule::Weekly => Some(from_date + Duration::days(7)),
        RecurrenceRule::Monthly => from_date.checked_add_months(Months::new(1)),
    }
}

/// Returns true if a given recurrence rule is scheduled for `date`.
pub fn is_due_on(date: NaiveDate, rule: RecurrenceRule) -> bool {
    match rule {
        RecurrenceRule::Weekdays => !matches!(date.weekday(), Weekday::Sat | Weekday::Sun),
        _ => true,
    }
}

/// Calculates (current_streak, longest_streak) given ISO completion dates and `today`.
pub fn calculate_streaks(
    log_dates: &[String],
    today: NaiveDate,
    rule: RecurrenceRule,
) -> (i32, i32) {
    let mut parsed: Vec<NaiveDate> = log_dates.iter().filter_map(|s| parse_iso_date(s)).collect();
    if parsed.is_empty() {
        return (0, 0);
    }

    parsed.sort();
    parsed.dedup();

    // Longest streak calculation
    let mut longest = 1;
    let mut run = 1;
    for pair in parsed.windows(2) {
        let prev = pair[0];
        let curr = pair[1];
        let is_consecutive = match rule {
            RecurrenceRule::Weekly => (curr - prev).num_days() <= 7,
            RecurrenceRule::Weekdays => {
                next_occurrence(prev, RecurrenceRule::Weekdays) == Some(curr)
            }
            RecurrenceRule::Monthly => next_occurrence(prev, RecurrenceRule::Monthly)
                .map(|expected| (curr - expected).num_days().abs() <= 3)
                .unwrap_or(false),
            _ => (curr - prev).num_days() == 1,
        };
        if is_consecutive {
            run += 1;
            if run > longest {
                longest = run;
            }
        } else {
            run = 1;
        }
    }

    // Current streak calculation walking backwards from today (or previous scheduled day)
    let set: HashSet<NaiveDate> = parsed.into_iter().collect();
    let mut cursor = today;
    if !set.contains(&cursor) {
        cursor = match rule {
            RecurrenceRule::Weekdays => {
                let mut prev = today - Duration::days(1);
                while matches!(prev.weekday(), Weekday::Sat | Weekday::Sun) {
                    prev -= Duration::days(1);
                }
                prev
            }
            RecurrenceRule::Weekly => today - Duration::days(7),
            RecurrenceRule::Monthly => today.checked_sub_months(Months::new(1)).unwrap_or(today),
            _ => today - Duration::days(1),
        };
    }

    let mut current = 0;
    while set.contains(&cursor) {
        current += 1;
        cursor = match rule {
            RecurrenceRule::Weekdays => {
                let mut prev = cursor - Duration::days(1);
                while matches!(prev.weekday(), Weekday::Sat | Weekday::Sun) {
                    prev -= Duration::days(1);
                }
                prev
            }
            RecurrenceRule::Weekly => cursor - Duration::days(7),
            RecurrenceRule::Monthly => match cursor.checked_sub_months(Months::new(1)) {
                Some(d) => d,
                None => break,
            },
            _ => cursor - Duration::days(1),
        };
    }

    (current, longest.max(current))
}
