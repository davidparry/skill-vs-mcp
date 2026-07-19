//! Age calculation and age-band classification. Pure functions — no I/O, no clock.

use crate::model::AgeBand;
use chrono::{Datelike, NaiveDate};

/// Full years elapsed between `birth_date` and `today`, birthday-aware.
///
/// Returns `0` if `birth_date` is in the future relative to `today`.
pub fn age_on(birth_date: NaiveDate, today: NaiveDate) -> u32 {
    if birth_date > today {
        return 0;
    }
    let mut years = today.year() - birth_date.year();
    // Subtract a year if the birthday hasn't occurred yet this year.
    if (today.month(), today.day()) < (birth_date.month(), birth_date.day()) {
        years -= 1;
    }
    years.max(0) as u32
}

/// Classify an age into a life-stage band.
pub fn age_band(age: u32) -> AgeBand {
    match age {
        0..=12 => AgeBand::Child,
        13..=17 => AgeBand::Teen,
        18..=25 => AgeBand::YoungAdult,
        26..=40 => AgeBand::Adult,
        41..=64 => AgeBand::MiddleAge,
        _ => AgeBand::Senior,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn age_after_birthday_this_year() {
        assert_eq!(age_on(date(1990, 1, 1), date(2020, 6, 1)), 30);
    }

    #[test]
    fn age_before_birthday_this_year_is_one_less() {
        assert_eq!(age_on(date(1990, 12, 31), date(2020, 6, 1)), 29);
    }

    #[test]
    fn age_exactly_on_birthday_counts_the_year() {
        assert_eq!(age_on(date(2000, 6, 1), date(2020, 6, 1)), 20);
    }

    #[test]
    fn leap_day_birthday_before_feb_29() {
        // On Feb 28 the leap-day birthday has not yet occurred.
        assert_eq!(age_on(date(2000, 2, 29), date(2020, 2, 28)), 19);
        assert_eq!(age_on(date(2000, 2, 29), date(2020, 3, 1)), 20);
    }

    #[test]
    fn future_birth_date_is_zero() {
        assert_eq!(age_on(date(2030, 1, 1), date(2020, 1, 1)), 0);
    }

    #[test]
    fn age_bands_cover_boundaries() {
        assert_eq!(age_band(0), AgeBand::Child);
        assert_eq!(age_band(12), AgeBand::Child);
        assert_eq!(age_band(13), AgeBand::Teen);
        assert_eq!(age_band(17), AgeBand::Teen);
        assert_eq!(age_band(18), AgeBand::YoungAdult);
        assert_eq!(age_band(25), AgeBand::YoungAdult);
        assert_eq!(age_band(26), AgeBand::Adult);
        assert_eq!(age_band(40), AgeBand::Adult);
        assert_eq!(age_band(41), AgeBand::MiddleAge);
        assert_eq!(age_band(64), AgeBand::MiddleAge);
        assert_eq!(age_band(65), AgeBand::Senior);
        assert_eq!(age_band(120), AgeBand::Senior);
    }
}
