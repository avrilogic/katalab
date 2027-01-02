use std::collections::BTreeMap;

use time::Date;

/// Counts the days in a row whose list was done, back from today (story 7). One missed day a
/// week, Monday to Sunday, does not break it; today does not break it either, while it is
/// still going. `done` holds the days as YYYY-MM-DD.
pub fn streak(done: &BTreeMap<String, bool>, today: &str) -> i32 {
    let (Some(start), Some(first)) = (super::date(today), done.keys().next()) else {
        return 0;
    };
    let first = first.as_str().min(today);
    let (mut n, mut free_week) = (0, None);
    let days = std::iter::successors(Some(start), |d: &Date| d.previous_day());
    for d in days {
        let key = d.to_string();
        if key.as_str() < first {
            break;
        }
        if done.get(&key) == Some(&true) {
            n += 1;
        } else if key != today {
            let (year, week, _) = d.to_iso_week_date();
            if free_week == Some((year, week)) {
                break;
            }
            free_week = Some((year, week));
        }
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2026-12-17 is a Thursday.
    #[test]
    fn days_in_a_row() {
        for (done, today, want) in [
            (&[][..], 17, 0),
            (&[17], 17, 1),
            // Today is still going.
            (&[15, 16], 17, 2),
            // Tuesday is free.
            (&[14, 16, 17], 17, 3),
            // Two missed in one week.
            (&[14, 17], 17, 1),
            // The 15th and the 16th.
            (&[10, 11, 12, 14, 17], 17, 1),
            // Sunday the 13th is free, in a week of its own.
            (&[12, 14, 15, 16], 17, 4),
            // The 13th is free, the 12th in the same week breaks it.
            (&[11, 14], 15, 1),
        ] {
            let day = |d: &i32| format!("2026-12-{d}");
            let list = done.iter().map(|d| (day(d), true)).collect();
            assert_eq!(streak(&list, &day(&today)), want, "{done:?} on {today}");
        }
    }
}
