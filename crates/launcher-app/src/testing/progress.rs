//! Fakes for progress reporting and time.

use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use crate::ports::{Clock, ProgressEvent, ProgressSink, Stage};

/// A progress report, owned so it can be kept after the operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedEvent {
    /// Files completed.
    pub files_done: usize,
    /// Files in total.
    pub files_total: usize,
    /// Bytes received.
    pub bytes_done: u64,
    /// Bytes in total.
    pub bytes_total: u64,
    /// The file that produced the report.
    pub current: Option<String>,
}

/// A [`ProgressSink`] that keeps every report and every stage.
#[derive(Debug, Default)]
pub struct RecordingProgress {
    events: Mutex<Vec<RecordedEvent>>,
    stages: Mutex<Vec<Stage>>,
}

impl RecordingProgress {
    /// A sink with no reports.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The reports received so far.
    #[must_use]
    pub fn events(&self) -> Vec<RecordedEvent> {
        self.events
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// The stages announced so far, in order.
    #[must_use]
    pub fn stages(&self) -> Vec<Stage> {
        self.stages
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl ProgressSink for RecordingProgress {
    fn stage(&self, stage: Stage) {
        self.stages
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(stage);
    }

    fn report(&self, event: &ProgressEvent<'_>) {
        self.events
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(RecordedEvent {
                files_done: event.files_done,
                files_total: event.files_total,
                bytes_done: event.bytes_done,
                bytes_total: event.bytes_total,
                current: event.current.map(ToString::to_string),
            });
    }
}

/// A [`Clock`] that only moves when told to.
#[derive(Debug, Default)]
pub struct ManualClock(Mutex<Duration>);

impl ManualClock {
    /// A clock at zero.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Moves the clock forward by `step`.
    pub fn advance(&self, step: Duration) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) += step;
    }
}

impl Clock for ManualClock {
    fn elapsed(&self) -> Duration {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
