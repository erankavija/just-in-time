//! Injectable clock abstraction for time-dependent storage logic.
//!
//! Lease expiry and heartbeat freshness need "the current time", but reading it
//! directly from the system clock makes the surrounding logic untestable without
//! real wall-clock delays: a test must `sleep` for a TTL to elapse and then race
//! the assertion against build load. This module lets those code paths obtain the
//! current time from a [`Clock`] so tests can drive time deterministically.
//!
//! Production code uses [`SystemClock`], which delegates to [`jiff::Timestamp::now`],
//! so behavior is identical to reading the system clock directly.

use jiff::Timestamp;

/// Source of the current time for expiry and freshness computations.
///
/// Implementors return "now" from [`now`](Clock::now). Production uses
/// [`SystemClock`]; tests can supply a fixed or advanceable clock so that
/// TTL/staleness boundaries are exercised without real delays.
pub trait Clock: std::fmt::Debug + Send + Sync {
    /// Return the current time as a UTC timestamp.
    fn now(&self) -> Timestamp;
}

/// Production [`Clock`] that reads the real system clock.
///
/// Delegates to [`jiff::Timestamp::now`], so code routed through a `SystemClock`
/// behaves exactly as if it called `Timestamp::now()` directly.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Timestamp {
        Timestamp::now()
    }
}

#[cfg(test)]
mod test_support {
    use super::*;
    use std::sync::atomic::{AtomicI64, Ordering};

    /// Test-only clock whose "now" is set explicitly and can be advanced.
    ///
    /// Backed by an atomic millisecond counter so it can be shared across
    /// threads while a test moves time forward deterministically.
    #[derive(Debug)]
    pub(crate) struct FixedClock {
        millis: AtomicI64,
    }

    impl FixedClock {
        /// Create a clock reporting `instant` as the current time.
        pub(crate) fn new(instant: Timestamp) -> Self {
            Self {
                millis: AtomicI64::new(instant.as_millisecond()),
            }
        }

        /// Overwrite the reported time.
        pub(crate) fn set(&self, instant: Timestamp) {
            self.millis
                .store(instant.as_millisecond(), Ordering::SeqCst);
        }
    }

    impl Clock for FixedClock {
        fn now(&self) -> Timestamp {
            Timestamp::from_millisecond(self.millis.load(Ordering::SeqCst))
                .expect("FixedClock millis in range")
        }
    }
}

#[cfg(test)]
pub(crate) use test_support::FixedClock;

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::SignedDuration;

    #[test]
    fn test_system_clock_is_monotonic() {
        let clock = SystemClock;
        let a = clock.now();
        let b = clock.now();
        assert!(b >= a);
    }

    #[test]
    fn test_fixed_clock_reports_and_advances() {
        let base = Timestamp::now();
        let clock = FixedClock::new(base);
        assert_eq!(clock.now().as_millisecond(), base.as_millisecond());

        let later = base + SignedDuration::from_secs(90);
        clock.set(later);
        assert_eq!(clock.now().as_millisecond(), later.as_millisecond());
    }
}
