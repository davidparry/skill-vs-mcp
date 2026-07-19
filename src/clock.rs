//! Clock abstraction.
//!
//! The recommendation engine needs to know the current date, but must not depend
//! directly on the system clock — that would make it non-deterministic and
//! untestable. Instead it depends on the [`Clock`] trait (Dependency Inversion).
//! The binary injects [`SystemClock`]; tests inject [`FixedClock`].

use chrono::NaiveDate;

/// Abstraction over "what day is it today".
pub trait Clock: Send + Sync {
    /// The current local date, as understood by the server.
    fn today(&self) -> NaiveDate;
}

/// Production clock backed by the host's local system date.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn today(&self) -> NaiveDate {
        chrono::Local::now().date_naive()
    }
}

/// Deterministic clock for tests and reproducible benchmarks.
#[derive(Debug, Clone, Copy)]
pub struct FixedClock(pub NaiveDate);

impl Clock for FixedClock {
    fn today(&self) -> NaiveDate {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_clock_returns_its_configured_date() {
        let date = NaiveDate::from_ymd_opt(2020, 2, 29).unwrap();
        let clock = FixedClock(date);
        assert_eq!(clock.today(), date);
        // Repeated calls are stable.
        assert_eq!(clock.today(), clock.today());
    }

    #[test]
    fn system_clock_returns_a_plausible_present_date() {
        // Can't assert an exact value without freezing time, but it must be a real
        // date at or after the moment this code was written.
        let floor = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        assert!(SystemClock.today() >= floor);
    }
}
