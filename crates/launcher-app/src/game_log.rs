//! The game's recent output, kept in a bounded buffer (`docs/RENDIMIENTO.md`, section 5).

use std::collections::VecDeque;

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
    fn starts_empty_and_keeps_at_least_one_line() {
        let mut log = GameLog::with_capacity(0);
        assert!(log.is_empty());
        log.push(line("only"));
        log.push(line("last"));
        assert_eq!(log.len(), 1);
    }
}
