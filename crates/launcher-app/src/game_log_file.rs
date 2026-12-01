//! The log file of one play: what the player sees, written to disk without secrets and
//! without growing forever.

use std::fmt;

use launcher_domain::log_redaction::Redactor;

use crate::ports::{LogWriter, OutputLine};

/// The most a log file receives. A game stuck in an error loop can print without end; past
/// this the file gets a last line saying so and nothing else.
pub const MAX_LOG_FILE_BYTES: usize = 8 * 1024 * 1024;
/// The last line of a file that reached [`MAX_LOG_FILE_BYTES`].
pub const LIMIT_REACHED_LINE: &str = "[infernales] log size limit reached; the rest is not saved";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Writing,
    Full,
    Failed,
}

/// Receives the lines of a play and writes the redacted ones to a [`LogWriter`]. A failure to
/// write never reaches the game: after the first one the file is simply left as it is.
pub struct GameLogFile {
    writer: Box<dyn LogWriter>,
    redactor: Redactor,
    written: usize,
    state: State,
}

impl GameLogFile {
    /// A log that writes to `writer` through `redactor`.
    #[must_use]
    pub fn new(writer: Box<dyn LogWriter>, redactor: Redactor) -> Self {
        Self {
            writer,
            redactor,
            written: 0,
            state: State::Writing,
        }
    }

    /// Writes a line of the launcher itself, such as the header with the versions.
    pub fn note(&mut self, text: &str) {
        self.append(text);
    }

    /// Writes a line the game printed.
    pub fn write(&mut self, line: &OutputLine) {
        self.append(&line.text);
    }

    fn append(&mut self, text: &str) {
        if self.state != State::Writing {
            return;
        }
        let redacted = self.redactor.redact(text);
        // The line break counts too.
        let size = redacted.len() + 1;
        if self.written + size > MAX_LOG_FILE_BYTES {
            self.state = State::Full;
            let _ = self.writer.write_line(LIMIT_REACHED_LINE);
            return;
        }
        match self.writer.write_line(&redacted) {
            Ok(()) => self.written += size,
            Err(_) => self.state = State::Failed,
        }
    }
}

impl fmt::Debug for GameLogFile {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("GameLogFile")
            .field("written", &self.written)
            .field("state", &self.state)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use launcher_domain::instance::{InstanceId, Timestamp};

    use super::*;
    use crate::ports::{GameLogStore, OutputStream};
    use crate::testing::InMemoryGameLogs;

    fn line(text: &str) -> OutputLine {
        OutputLine {
            stream: OutputStream::Stdout,
            text: text.to_owned(),
        }
    }

    fn open(logs: &InMemoryGameLogs) -> GameLogFile {
        let writer = logs
            .create(&InstanceId::from_bits(1), Timestamp::from_unix_seconds(0))
            .unwrap();
        let redactor = Redactor::new(
            vec!["secret-token-1".to_owned()],
            Some("/home/ana"),
            "/data",
        );
        GameLogFile::new(writer, redactor)
    }

    fn lines_written(logs: &InMemoryGameLogs) -> Vec<String> {
        logs.files(&InstanceId::from_bits(1))
            .into_iter()
            .flat_map(|(_, lines)| lines)
            .collect()
    }

    #[test]
    fn writes_the_lines_in_order_without_secrets_or_personal_folders() {
        let logs = InMemoryGameLogs::new();
        let mut file = open(&logs);

        file.note("Infernales 0.1.0");
        file.write(&line("Setting user: Steve"));
        file.write(&line("accessToken=secret-token-1"));
        file.write(&line("saved /home/ana/Pictures/a.png"));

        assert_eq!(
            lines_written(&logs),
            [
                "Infernales 0.1.0",
                "Setting user: Steve",
                "accessToken=<hidden>",
                "saved <home>/Pictures/a.png"
            ]
        );
    }

    #[test]
    fn stops_at_the_size_limit_with_one_last_line() {
        let logs = InMemoryGameLogs::new();
        let mut file = open(&logs);
        let big = "x".repeat(1024 * 1024 - 1);

        for _ in 0..12 {
            file.write(&line(&big));
        }
        file.write(&line("never written"));

        let written = lines_written(&logs);
        assert_eq!(written.len(), 9);
        assert_eq!(written.last().map(String::as_str), Some(LIMIT_REACHED_LINE));
        assert!(!written.contains(&"never written".to_owned()));
    }

    #[test]
    fn a_write_failure_stops_the_file_without_failing() {
        let logs = InMemoryGameLogs::new();
        let mut file = open(&logs);
        file.write(&line("before"));

        logs.fail_writes_from_now_on();
        file.write(&line("lost"));
        logs.stop_failing();
        file.write(&line("also lost"));

        assert_eq!(lines_written(&logs), ["before"]);
    }
}
