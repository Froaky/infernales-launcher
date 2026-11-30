//! The game's recent output, kept in a bounded buffer (`docs/RENDIMIENTO.md`, section 5).

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use crate::ports::OutputLine;

/// Lines kept by default: enough to read a crash, small enough to stay flat in memory.
pub const GAME_LOG_LINES: usize = 5000;

/// The last lines the game wrote. When full, each new line drops the oldest one.
#[derive(Debug, Clone)]
pub struct GameLog {
    lines: VecDeque<OutputLine>,
    capacity: usize,
}

impl GameLog {
    /// A log that keeps the last [`GAME_LOG_LINES`] lines.
    #[must_use]
    pub fn new() -> Self {
        Self::with_capacity(GAME_LOG_LINES)
    }

    /// A log that keeps the last `capacity` lines (at least one).
    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        let capacity = capacity.max(1);
        Self {
            lines: VecDeque::with_capacity(capacity),
            capacity,
        }
    }

    /// Adds `line`, dropping the oldest one when the log is full.
    pub fn push(&mut self, line: OutputLine) {
        if self.lines.len() == self.capacity {
            self.lines.pop_front();
        }
        self.lines.push_back(line);
    }

    /// The kept lines, oldest first.
    pub fn lines(&self) -> impl Iterator<Item = &OutputLine> {
        self.lines.iter()
    }

    /// How many lines are kept.
    #[must_use]
    pub fn len(&self) -> usize {
        self.lines.len()
    }

    /// Whether no line was kept yet.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }
}

impl Default for GameLog {
    fn default() -> Self {
        Self::new()
    }
}

/// A [`GameLog`] shared between the task that follows the game and whoever reads it. Clones
/// share the same lines.
#[derive(Debug, Clone, Default)]
pub struct SharedGameLog(Arc<Mutex<GameLog>>);

impl SharedGameLog {
    /// An empty log that keeps the last [`GAME_LOG_LINES`] lines.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `line`, dropping the oldest one when the log is full.
    pub fn push(&self, line: OutputLine) {
        self.lock().push(line);
    }

    /// A copy of the kept lines, oldest first.
    #[must_use]
    pub fn lines(&self) -> Vec<OutputLine> {
        self.lock().lines().cloned().collect()
    }

    fn lock(&self) -> MutexGuard<'_, GameLog> {
        // A poisoned lock only means a writer panicked; the lines are still usable.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Longest wait before new output reaches the user.
pub const LOG_BATCH_INTERVAL: Duration = Duration::from_millis(100);
/// Most lines in one batch.
pub const LOG_BATCH_LINES: usize = 200;

/// Groups output lines so the window receives a few batches per second instead of one message
/// per line: a batch is due after [`LOG_BATCH_INTERVAL`] or [`LOG_BATCH_LINES`] lines,
/// whichever comes first. Time comes from the caller, read from a [`Clock`](crate::ports::Clock).
#[derive(Debug, Default)]
pub struct LogBatcher {
    pending: Vec<OutputLine>,
    opened_at: Option<Duration>,
}

impl LogBatcher {
    /// A batcher with nothing pending.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `line`, received at `now`.
    pub fn push(&mut self, line: OutputLine, now: Duration) {
        self.opened_at.get_or_insert(now);
        self.pending.push(line);
    }

    /// When the pending batch must be sent at the latest, if there is one.
    #[must_use]
    pub fn deadline(&self) -> Option<Duration> {
        self.opened_at.map(|opened| opened + LOG_BATCH_INTERVAL)
    }

    /// Whether the pending batch must be sent at `now`.
    #[must_use]
    pub fn is_due(&self, now: Duration) -> bool {
        self.pending.len() >= LOG_BATCH_LINES || self.deadline().is_some_and(|due| now >= due)
    }

    /// Takes the pending lines, oldest first; nothing is pending afterwards.
    pub fn take(&mut self) -> Vec<OutputLine> {
        self.opened_at = None;
        std::mem::take(&mut self.pending)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::OutputStream;

    fn line(text: &str) -> OutputLine {
        OutputLine {
            stream: OutputStream::Stdout,
            text: text.to_owned(),
        }
    }

    #[test]
    fn keeps_only_the_most_recent_lines() {
        let mut log = GameLog::with_capacity(3);
        for text in ["a", "b", "c", "d", "e"] {
            log.push(line(text));
        }

        let kept: Vec<&str> = log.lines().map(|line| line.text.as_str()).collect();

        assert_eq!(kept, ["c", "d", "e"]);
        assert_eq!(log.len(), 3);
    }

    #[test]
    fn never_grows_past_the_default_capacity() {
        let mut log = GameLog::new();
        for number in 0..GAME_LOG_LINES + 10 {
            log.push(line(&number.to_string()));
        }
        assert_eq!(log.len(), GAME_LOG_LINES);
        assert_eq!(log.lines().next().unwrap().text, "10");
    }

    #[test]
    fn clones_of_a_shared_log_see_the_same_lines() {
        let log = SharedGameLog::new();
        let reader = log.clone();

        log.push(line("a"));
        log.push(line("b"));

        let kept: Vec<String> = reader.lines().into_iter().map(|line| line.text).collect();
        assert_eq!(kept, ["a", "b"]);
    }

    #[test]
    fn a_batch_is_due_after_the_interval() {
        let mut batcher = LogBatcher::new();
        assert_eq!(batcher.deadline(), None);
        assert!(!batcher.is_due(Duration::from_secs(9)));

        batcher.push(line("a"), Duration::from_millis(1000));
        batcher.push(line("b"), Duration::from_millis(1050));

        assert_eq!(batcher.deadline(), Some(Duration::from_millis(1100)));
        assert!(!batcher.is_due(Duration::from_millis(1099)));
        assert!(batcher.is_due(Duration::from_millis(1100)));
        let batch: Vec<String> = batcher.take().into_iter().map(|line| line.text).collect();
        assert_eq!(batch, ["a", "b"]);
        assert_eq!(batcher.deadline(), None);
    }

    #[test]
    fn a_full_batch_is_due_at_once() {
        let mut batcher = LogBatcher::new();
        let now = Duration::from_millis(5);
        for number in 0..LOG_BATCH_LINES {
            assert!(!batcher.is_due(now));
            batcher.push(line(&number.to_string()), now);
        }
        assert!(batcher.is_due(now));
        assert_eq!(batcher.take().len(), LOG_BATCH_LINES);
    }

    #[test]
    fn starts_empty_and_keeps_at_least_one_line() {
        let mut log = GameLog::with_capacity(0);
        assert!(log.is_empty());
        log.push(line("only"));
        log.push(line("last"));
        assert_eq!(log.len(), 1);
    }
}
