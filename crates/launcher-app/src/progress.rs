//! Limits how often progress reaches the user.

use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use crate::ports::{Clock, ProgressEvent, ProgressSink, Stage};

/// Shortest time between two forwarded reports: about ten per second.
pub const PROGRESS_INTERVAL: Duration = Duration::from_millis(100);

/// A [`ProgressSink`] that forwards at most one report per [`PROGRESS_INTERVAL`] to another
/// sink. Stage changes, the first report of each stage and the report that completes the
/// operation are always forwarded.
#[derive(Debug)]
pub struct ThrottledProgress<S, C> {
    sink: S,
    clock: C,
    last_forwarded: Mutex<Option<Duration>>,
}

impl<S: ProgressSink, C: Clock> ThrottledProgress<S, C> {
    /// Wraps `sink`, measuring time with `clock`.
    #[must_use]
    pub fn new(sink: S, clock: C) -> Self {
        Self {
            sink,
            clock,
            last_forwarded: Mutex::new(None),
        }
    }

    /// Whether a report at `now` may be forwarded, remembering it if so.
    fn claim_slot(&self, now: Duration, is_complete: bool) -> bool {
        // A poisoned lock only means another report panicked; the timestamp is still usable.
        let mut last = self
            .last_forwarded
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let is_due = last.is_none_or(|last| now.saturating_sub(last) >= PROGRESS_INTERVAL);
        if is_due || is_complete {
            *last = Some(now);
        }
        is_due || is_complete
    }
}

impl<S: ProgressSink, C: Clock> ProgressSink for ThrottledProgress<S, C> {
    fn report(&self, event: &ProgressEvent<'_>) {
        if self.claim_slot(self.clock.elapsed(), event.is_complete()) {
            self.sink.report(event);
        }
    }

    fn stage(&self, stage: Stage) {
        *self
            .last_forwarded
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = None;
        self.sink.stage(stage);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{ManualClock, RecordingProgress};

    fn event(files_done: usize) -> ProgressEvent<'static> {
        ProgressEvent {
            files_done,
            files_total: 10,
            bytes_done: 0,
            bytes_total: 0,
            current: None,
        }
    }

    #[test]
    fn forwards_at_most_one_report_per_interval() {
        let clock = ManualClock::new();
        let throttled = ThrottledProgress::new(RecordingProgress::new(), &clock);

        throttled.report(&event(1));
        throttled.report(&event(2));
        clock.advance(Duration::from_millis(99));
        throttled.report(&event(3));
        clock.advance(Duration::from_millis(1));
        throttled.report(&event(4));

        let forwarded: Vec<usize> = throttled
            .sink
            .events()
            .iter()
            .map(|event| event.files_done)
            .collect();
        assert_eq!(forwarded, [1, 4]);
    }

    #[test]
    fn always_forwards_the_report_that_completes_the_operation() {
        let clock = ManualClock::new();
        let throttled = ThrottledProgress::new(RecordingProgress::new(), &clock);

        throttled.report(&event(9));
        throttled.report(&event(10));

        assert_eq!(throttled.sink.events().len(), 2);
    }

    #[test]
    fn forwards_stage_changes_and_the_first_report_of_each_stage() {
        let clock = ManualClock::new();
        let throttled = ThrottledProgress::new(RecordingProgress::new(), &clock);

        throttled.report(&event(1));
        throttled.stage(Stage::DownloadingJava);
        throttled.report(&event(2));
        throttled.report(&event(3));

        let forwarded: Vec<usize> = throttled
            .sink
            .events()
            .iter()
            .map(|event| event.files_done)
            .collect();
        assert_eq!(forwarded, [1, 2]);
        assert_eq!(throttled.sink.stages(), [Stage::DownloadingJava]);
    }

    #[test]
    fn forwards_about_ten_reports_per_second_under_a_flood() {
        let clock = ManualClock::new();
        let throttled = ThrottledProgress::new(RecordingProgress::new(), &clock);

        for _ in 0..1000 {
            throttled.report(&event(1));
            clock.advance(Duration::from_millis(1));
        }

        assert_eq!(throttled.sink.events().len(), 10);
    }
}
