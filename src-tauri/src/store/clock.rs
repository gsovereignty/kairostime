//! Injectable clock abstraction.
//!
//! Deterministic time is a Wave 0 requirement: the tickler/defer tests (Plan 03)
//! and journal prompt-rotation tests (Plan 04) must be reproducible. Production
//! code uses [`SystemClock`]; tests inject a [`FixedClock`] returning a
//! constructor-supplied instant.

use chrono::{DateTime, Utc};

/// A source of "now". Inject this anywhere time-dependent logic runs so tests
/// can pin the clock and stay deterministic.
pub trait Clock: Send + Sync {
    /// The current wall-clock instant (UTC).
    fn now(&self) -> DateTime<Utc>;
}

/// Real clock backed by [`chrono::Utc::now`].
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}

/// Test double that always returns a fixed instant supplied at construction.
#[derive(Debug, Clone, Copy)]
pub struct FixedClock {
    instant: DateTime<Utc>,
}

impl FixedClock {
    /// Construct a clock pinned to `instant`.
    pub fn new(instant: DateTime<Utc>) -> Self {
        Self { instant }
    }
}

impl Clock for FixedClock {
    fn now(&self) -> DateTime<Utc> {
        self.instant
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn fixed_clock_is_deterministic() {
        let t = Utc.with_ymd_and_hms(2026, 6, 14, 9, 0, 0).unwrap();
        let clock = FixedClock::new(t);
        assert_eq!(clock.now(), t);
        assert_eq!(clock.now(), t, "FixedClock must return the same instant");
    }

    #[test]
    fn system_clock_advances() {
        let clock = SystemClock;
        let a = clock.now();
        let b = clock.now();
        assert!(b >= a);
    }
}
