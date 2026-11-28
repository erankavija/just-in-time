//! The end of a wait bounded by a configured timeout.

use std::time::{Duration, Instant};

/// When a wait of some timeout ends. A timeout the monotonic clock cannot
/// represent as an instant yields no deadline, and the wait runs unbounded
/// rather than panicking on the addition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Deadline(Option<Instant>);

impl Deadline {
    /// Return a deadline `timeout` after `now`, or no deadline if the instant overflows.
    #[must_use]
    pub fn after(now: Instant, timeout: Duration) -> Self {
        Self(now.checked_add(timeout))
    }

    /// Time left at `now`: zero once the deadline has passed, `None` when there
    /// is no deadline.
    #[must_use]
    pub fn remaining(self, now: Instant) -> Option<Duration> {
        self.0
            .map(|deadline| deadline.saturating_duration_since(now))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deadline_after_unrepresentable_timeout_leaves_the_wait_unbounded() {
        let now = Instant::now();

        assert_eq!(Deadline::after(now, Duration::MAX).remaining(now), None);
    }

    #[test]
    fn test_deadline_remaining_runs_down_to_zero_and_stays_there() {
        let now = Instant::now();
        let timeout = Duration::from_secs(5);
        let deadline = Deadline::after(now, timeout);

        assert_eq!(deadline.remaining(now), Some(timeout));
        assert_eq!(deadline.remaining(now + timeout * 2), Some(Duration::ZERO));
    }
}
