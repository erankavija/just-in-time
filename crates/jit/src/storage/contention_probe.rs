//! Test helpers for observing lock contention through refusals and admissions,
//! with waits bounded only while the observed set makes no progress.

use std::collections::HashSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::ThreadId;
use std::time::{Duration, Instant};

/// Maximum time contention may make no progress before a test reports a stall.
///
/// Any observed progress resets the bound; it catches an unresponsive holder
/// without turning a slow but moving lock into a failure or hanging CI forever.
pub(crate) const CONTENTION_STALL_LIMIT: Duration = Duration::from_secs(30);

/// Interval between observations of a subject a test is waiting on.
///
/// Short enough that the wait ends promptly once the subject moves, long enough
/// to leave the contenders the CPU while the waiting thread polls them.
const PROGRESS_POLL_INTERVAL: Duration = Duration::from_millis(1);

/// A wait bound reset whenever its observed subject makes progress.
#[derive(Debug)]
pub(crate) struct ProgressWatch {
    progressed_at: Instant,
}

impl ProgressWatch {
    /// Start watching, treating the moment of construction as progress.
    pub(crate) fn new() -> Self {
        Self {
            progressed_at: Instant::now(),
        }
    }

    /// Reset on progress; otherwise panic with `describe_stall`'s message once
    /// the subject has been still for [`CONTENTION_STALL_LIMIT`].
    pub(crate) fn observe(
        &mut self,
        progressed: bool,
        describe_stall: impl FnOnce(Duration) -> String,
    ) {
        if progressed {
            self.progressed_at = Instant::now();
            return;
        }
        let stalled_for = self.progressed_at.elapsed();
        assert!(
            stalled_for < CONTENTION_STALL_LIMIT,
            "{}",
            describe_stall(stalled_for)
        );
    }
}

/// Shared observations of contention. Refusals prove each thread met a held
/// lock; admissions let queued threads observe progress and broken exclusion.
#[derive(Debug, Default)]
pub(crate) struct Contenders {
    refused: Mutex<HashSet<ThreadId>>,
    admitted: AtomicUsize,
    admitted_unrefused: AtomicUsize,
}

impl Contenders {
    pub(crate) fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    /// Record that the calling thread's wait for the lock expired.
    ///
    /// Returns whether this is the first refusal this contender has recorded.
    pub(crate) fn record_refusal(&self) -> bool {
        self.locked_refusals().insert(std::thread::current().id())
    }

    pub(crate) fn refused_count(&self) -> usize {
        self.locked_refusals().len()
    }

    /// Record an admission and whether the thread had first recorded a refusal.
    pub(crate) fn record_admission(&self) {
        if !self
            .locked_refusals()
            .contains(&std::thread::current().id())
        {
            self.admitted_unrefused.fetch_add(1, Ordering::SeqCst);
        }
        self.admitted.fetch_add(1, Ordering::SeqCst);
    }

    pub(crate) fn admitted_count(&self) -> usize {
        self.admitted.load(Ordering::SeqCst)
    }

    /// Count admissions by contenders that never recorded a refusal.
    pub(crate) fn admitted_unrefused_count(&self) -> usize {
        self.admitted_unrefused.load(Ordering::SeqCst)
    }

    fn achieved(&self) -> (usize, usize) {
        (self.refused_count(), self.admitted_count())
    }

    /// Wait until `contender_count` distinct contenders have each been refused.
    ///
    /// # Panics
    ///
    /// Panics if a contender is admitted without a prior refusal, making the
    /// target unreachable, or if the set makes no progress for
    /// [`CONTENTION_STALL_LIMIT`].
    pub(crate) fn await_refusals(&self, contender_count: usize) {
        let mut watch = ProgressWatch::new();
        let mut achieved = self.achieved();
        while achieved.0 < contender_count {
            let refused_so_far = achieved.0;
            let admitted_unrefused = self.admitted_unrefused_count();
            assert!(
                admitted_unrefused == 0,
                "the lock let {admitted_unrefused} of {contender_count} \
                 contenders through without ever refusing them, so the \
                 {refused_so_far} refusals recorded are all there will ever be"
            );
            std::thread::sleep(PROGRESS_POLL_INTERVAL);
            let now_achieved = self.achieved();
            let progressed = now_achieved != achieved;
            achieved = now_achieved;
            let refused = achieved.0;
            watch.observe(progressed, |stalled_for| {
                format!(
                    "{refused} of {contender_count} contenders were refused the \
                     lock, and nothing the set does moved in {stalled_for:?}"
                )
            });
        }
    }

    fn locked_refusals(&self) -> std::sync::MutexGuard<'_, HashSet<ThreadId>> {
        self.refused
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// Retry `attempt` after a lock timeout, which means the caller is still queued.
/// `is_refusal` distinguishes that from an outcome decided inside the lock.
///
/// # Panics
///
/// Panics when the contender set makes no progress for
/// [`CONTENTION_STALL_LIMIT`].
pub(crate) fn admitted_when_reached<T, E: std::fmt::Display>(
    contenders: &Contenders,
    subject: &str,
    mut attempt: impl FnMut() -> Result<T, E>,
    is_refusal: impl Fn(&E) -> bool,
) -> Result<T, E> {
    let mut watch = ProgressWatch::new();
    let mut achieved = contenders.achieved();
    loop {
        match attempt() {
            Err(error) if is_refusal(&error) => {
                contenders.record_refusal();
                let now_achieved = contenders.achieved();
                let progressed = now_achieved != achieved;
                achieved = now_achieved;
                watch.observe(progressed, |stalled_for| {
                    format!(
                        "no contender for {subject} was admitted or newly refused \
                         in {stalled_for:?} while this one waited for it, so \
                         nothing is releasing it; the last wait ended with: {error}"
                    )
                });
            }
            decided => {
                contenders.record_admission();
                return decided;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn test_observe_resets_the_bound_on_every_progressing_observation() {
        let mut watch = ProgressWatch::new();
        // Far more observations than the bound allows in stalled succession;
        // each reports progress, so none of them spends it.
        (0..10_000).for_each(|_| watch.observe(true, |_| unreachable!("progress was reported")));
    }

    #[test]
    fn test_await_refusals_returns_once_every_contender_has_been_refused() {
        let contenders = Contenders::new();
        let contender_count = 4;
        let threads: Vec<_> = (0..contender_count)
            .map(|_| {
                let contenders = Arc::clone(&contenders);
                std::thread::spawn(move || contenders.record_refusal())
            })
            .collect();

        contenders.await_refusals(contender_count);

        assert_eq!(contenders.refused_count(), contender_count);
        assert!(
            threads.into_iter().all(|thread| thread.join().unwrap()),
            "each contender's first refusal is reported as progress"
        );
    }

    #[test]
    #[should_panic(expected = "the lock let 1 of 2 contenders through without ever refusing them")]
    fn test_await_refusals_reports_an_unreachable_target_rather_than_waiting_out_the_bound() {
        let contenders = Contenders::new();
        let admitted = Arc::clone(&contenders);
        // A contender that reaches the critical section having never met the
        // lock held: what a lock that has stopped excluding produces. It can
        // no longer contribute the refusal the wait below is counting.
        std::thread::spawn(move || admitted.record_admission())
            .join()
            .unwrap();

        contenders.await_refusals(2);
        // The expected message is the one this condition renders. The stall
        // bound renders a different one, so reaching that message instead is
        // what "waited the bound out" would look like here.
    }

    #[test]
    fn test_the_progress_a_wait_watches_moves_when_the_lock_lets_a_contender_through() {
        let contenders = Contenders::new();
        let contender = Arc::clone(&contenders);
        // Read from inside the contender so both records belong to one thread:
        // a contender refused and then let through, with no further contender
        // refused in between. A wait counting refusals alone sees nothing move
        // across that interval; the term the wait actually watches must.
        let (refused_only, then_admitted) = std::thread::spawn(move || {
            contender.record_refusal();
            let refused_only = contender.achieved();
            contender.record_admission();
            (refused_only, contender.achieved())
        })
        .join()
        .unwrap();

        assert_ne!(
            refused_only, then_admitted,
            "a contender the lock lets through is the set moving, so a waiter \
             behind it does not spend its bound across that interval"
        );
    }

    #[test]
    fn test_await_refusals_returns_for_a_contender_refused_before_the_lock_let_it_through() {
        let contenders = Contenders::new();
        let contender = Arc::clone(&contenders);
        let asking = std::thread::spawn(move || {
            contender.record_refusal();
            contender.record_admission();
        });

        contenders.await_refusals(1);
        asking.join().unwrap();

        assert_eq!(
            contenders.admitted_unrefused_count(),
            0,
            "a contender the lock refused before letting it through met the lock held"
        );
    }

    #[test]
    fn test_record_refusal_counts_each_contender_once_however_often_it_asks() {
        let contenders = Contenders::new();
        let repeats = 5;
        (0..repeats).for_each(|_| {
            contenders.record_refusal();
        });

        assert_eq!(
            contenders.refused_count(),
            1,
            "one thread refused repeatedly is one contender, not {repeats}"
        );
    }

    #[test]
    fn test_admitted_when_reached_returns_the_first_answer_the_lock_gives() {
        let contenders = Contenders::new();
        let refusals_before_admission = 3;
        let attempts = AtomicUsize::new(0);

        let admitted = admitted_when_reached(
            &contenders,
            "a lock that admits after being asked again",
            || match attempts.fetch_add(1, Ordering::SeqCst) {
                n if n < refusals_before_admission => Err("refused"),
                _ => Ok("admitted"),
            },
            |error| *error == "refused",
        );

        assert_eq!(admitted, Ok("admitted"));
        assert_eq!(
            attempts.load(Ordering::SeqCst),
            refusals_before_admission + 1,
            "every refusal is retried and the first decision is returned"
        );
        assert_eq!(
            contenders.admitted_count(),
            1,
            "the contender the lock let through is recorded as progress for the set"
        );
    }

    #[test]
    fn test_admitted_when_reached_records_an_admission_for_every_contender_let_through() {
        let contenders = Contenders::new();
        let contender_count = 4;

        let threads: Vec<_> = (0..contender_count)
            .map(|_| {
                let contenders = Arc::clone(&contenders);
                std::thread::spawn(move || {
                    admitted_when_reached(
                        &contenders,
                        "a lock that admits at once",
                        || Ok::<_, &str>(()),
                        |error| *error == "refused",
                    )
                })
            })
            .collect();
        threads
            .into_iter()
            .for_each(|thread| thread.join().unwrap().unwrap());

        assert_eq!(
            contenders.admitted_count(),
            contender_count,
            "each contender's own passage through the lock is progress the rest can see"
        );
    }

    #[test]
    fn test_admitted_when_reached_returns_a_decision_that_is_not_a_refusal() {
        let contenders = Contenders::new();

        let decided = admitted_when_reached(
            &contenders,
            "a lock whose operation fails",
            || Err::<(), _>("the operation was rejected"),
            |error| *error == "refused",
        );

        assert_eq!(decided, Err("the operation was rejected"));
        assert_eq!(
            contenders.refused_count(),
            0,
            "a rejection is the lock's answer, not a wait that expired"
        );
        assert_eq!(
            contenders.admitted_count(),
            1,
            "a caller the operation rejected still entered and left the critical section"
        );
    }
}
