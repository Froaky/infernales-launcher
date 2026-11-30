//! Time adapters: real waits, a monotonic clock, the calendar date and new identifiers.

use std::hash::{BuildHasher, RandomState};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use launcher_app::ports::{Clock, InstanceIds, Sleeper, WallClock};
use launcher_domain::instance::{InstanceId, Timestamp};

/// [`Sleeper`] backed by the `tokio` timer.
#[derive(Debug, Clone, Copy, Default)]
pub struct TokioSleeper;

impl Sleeper for TokioSleeper {
    fn sleep(&self, duration: Duration) -> impl Future<Output = ()> + Send {
        tokio::time::sleep(duration)
    }
}

/// [`Clock`] that measures time since it was created.
#[derive(Debug, Clone, Copy)]
pub struct SystemClock {
    start: Instant,
}

impl SystemClock {
    /// A clock starting now.
    #[must_use]
    pub fn new() -> Self {
        Self {
            start: Instant::now(),
        }
    }
}

impl Default for SystemClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for SystemClock {
    fn elapsed(&self) -> Duration {
        self.start.elapsed()
    }
}

/// The system's calendar clock.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemWallClock;

impl WallClock for SystemWallClock {
    fn now(&self) -> Timestamp {
        // A clock set before 1970 is a broken clock; the epoch is the safest reading.
        let seconds = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_secs());
        Timestamp::from_unix_seconds(seconds)
    }
}

/// Instance identifiers from the standard library's randomly keyed hasher, fed with the time
/// and a counter: unpredictable enough to never repeat in practice, without a random crate.
#[derive(Debug, Default)]
pub struct RandomInstanceIds {
    counter: AtomicU64,
}

impl RandomInstanceIds {
    /// A new source of identifiers.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl InstanceIds for RandomInstanceIds {
    fn new_id(&self) -> InstanceId {
        let count = self.counter.fetch_add(1, Ordering::Relaxed);
        let bits = RandomState::new().hash_one((SystemTime::now(), count));
        InstanceId::from_bits(bits)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn the_wall_clock_is_after_this_code_was_written() {
        assert!(SystemWallClock.now() > Timestamp::from_unix_seconds(1_764_000_000));
    }

    #[test]
    fn instance_ids_do_not_repeat() {
        let ids = RandomInstanceIds::new();
        let made: HashSet<InstanceId> = (0..1000).map(|_| ids.new_id()).collect();
        assert_eq!(made.len(), 1000);
    }

    #[test]
    fn the_clock_never_goes_backwards() {
        let clock = SystemClock::new();
        let first = clock.elapsed();
        assert!(clock.elapsed() >= first);
    }

    #[tokio::test(start_paused = true)]
    async fn the_sleeper_waits_for_the_requested_time() {
        let before = tokio::time::Instant::now();
        TokioSleeper.sleep(Duration::from_secs(5)).await;
        assert!(before.elapsed() >= Duration::from_secs(5));
    }
}
