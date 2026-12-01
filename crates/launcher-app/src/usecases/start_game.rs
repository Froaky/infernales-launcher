//! Use case: start the game and follow it, keeping its recent output.

use std::collections::VecDeque;

use launcher_domain::game_output::Log4jXmlDecoder;
use launcher_domain::launch::LaunchCommand;

use crate::game_log::SharedGameLog;
use crate::game_log_file::GameLogFile;
use crate::ports::{GameEvent, GameLauncher, GameProcess, OutputLine, OutputStream, ProcessError};

/// Starts `command` with `launcher`.
///
/// # Errors
/// Returns the [`ProcessError`] of the launcher (for example, a missing Java program).
pub fn start_game<L: GameLauncher>(
    launcher: &L,
    command: &LaunchCommand,
) -> Result<RunningGame<L::Process>, ProcessError> {
    Ok(RunningGame {
        process: launcher.start(command)?,
        log: SharedGameLog::new(),
        decoder: Log4jXmlDecoder::new(),
        ready: VecDeque::new(),
        file: None,
    })
}

/// A started game and the last lines it wrote.
#[derive(Debug)]
pub struct RunningGame<P> {
    process: P,
    log: SharedGameLog,
    decoder: Log4jXmlDecoder,
    /// Events already decoded and not returned yet (an XML log event can become several lines).
    ready: VecDeque<GameEvent>,
    file: Option<GameLogFile>,
}

impl<P: GameProcess> RunningGame<P> {
    /// Also writes every line the player sees to `file`, from now on.
    #[must_use]
    pub fn with_log_file(self, file: GameLogFile) -> Self {
        Self {
            file: Some(file),
            ..self
        }
    }

    /// Waits for the next line or the exit. Each line is also kept in [`RunningGame::log`].
    ///
    /// Standard output goes through [`Log4jXmlDecoder`], so the XML log events of old versions
    /// arrive as readable lines; everything else arrives as the game wrote it.
    ///
    /// # Errors
    /// Returns [`ProcessError::Io`] when the process cannot be followed.
    pub async fn next_event(&mut self) -> Result<GameEvent, ProcessError> {
        let event = loop {
            if let Some(event) = self.ready.pop_front() {
                break event;
            }
            let event = self.process.next_event().await?;
            self.decode(event);
        };
        if let GameEvent::Output(line) = &event {
            self.log.push(line.clone());
            if let Some(file) = &mut self.file {
                file.write(line);
            }
        }
        Ok(event)
    }

    fn decode(&mut self, event: GameEvent) {
        match event {
            GameEvent::Output(line) if line.stream == OutputStream::Stdout => {
                let lines = self.decoder.push(&line.text);
                self.ready.extend(stdout_events(lines));
            }
            GameEvent::Exited(status) => {
                // An event the game left open is shown before the exit.
                let lines = self.decoder.finish();
                self.ready.extend(stdout_events(lines));
                self.ready.push_back(GameEvent::Exited(status));
            }
            other @ GameEvent::Output(_) => self.ready.push_back(other),
        }
    }

    /// Ends the game now.
    ///
    /// # Errors
    /// Returns [`ProcessError::Io`] when the system refuses to end it.
    pub async fn kill(&mut self) -> Result<(), ProcessError> {
        self.process.kill().await
    }

    /// The last lines the game wrote, at most [`crate::game_log::GAME_LOG_LINES`]. Clone it
    /// to read the lines from elsewhere while the game runs.
    #[must_use]
    pub fn log(&self) -> &SharedGameLog {
        &self.log
    }
}

fn stdout_events(lines: Vec<String>) -> impl Iterator<Item = GameEvent> {
    lines.into_iter().map(|text| {
        GameEvent::Output(OutputLine {
            stream: OutputStream::Stdout,
            text,
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::{ExitStatus, OutputStream};
    use crate::testing::{Script, ScriptedGameLauncher};

    fn command(program: &str) -> LaunchCommand {
        LaunchCommand::new(program.to_owned(), Vec::new(), "game".to_owned())
    }

    #[tokio::test]
    async fn keeps_the_output_until_the_exit() {
        let launcher = ScriptedGameLauncher::new().program(
            "java",
            Script::exiting(&["[LWJGL] Version", "Setting user: Steve"], &["warning"], 0),
        );
        let mut game = start_game(&launcher, &command("java")).unwrap();

        let mut exit = None;
        while exit.is_none() {
            if let GameEvent::Exited(status) = game.next_event().await.unwrap() {
                exit = Some(status);
            }
        }

        assert_eq!(exit, Some(ExitStatus { code: Some(0) }));
        let lines = game.log().lines();
        let kept: Vec<(OutputStream, &str)> = lines
            .iter()
            .map(|line| (line.stream, line.text.as_str()))
            .collect();
        assert_eq!(
            kept,
            [
                (OutputStream::Stdout, "[LWJGL] Version"),
                (OutputStream::Stdout, "Setting user: Steve"),
                (OutputStream::Stderr, "warning"),
            ]
        );
    }

    async fn read_until_exit(
        game: &mut RunningGame<impl GameProcess>,
    ) -> Vec<(OutputStream, String)> {
        let mut shown = Vec::new();
        loop {
            match game.next_event().await.unwrap() {
                GameEvent::Output(line) => shown.push((line.stream, line.text)),
                GameEvent::Exited(_) => return shown,
            }
        }
    }

    #[tokio::test]
    async fn shows_the_xml_log_events_of_old_versions_as_readable_lines() {
        let launcher = ScriptedGameLauncher::new().program(
            "java",
            Script::exiting(
                &[
                    r#"  <log4j:Event logger="bao" timestamp="1" level="INFO" thread="main">"#,
                    "    <log4j:Message><![CDATA[Setting user: Dev]]></log4j:Message>",
                    "  </log4j:Event>",
                    "OpenAL initialized.",
                ],
                &["<log4j:Event is left alone on standard error"],
                0,
            ),
        );
        let mut game = start_game(&launcher, &command("java")).unwrap();

        let shown = read_until_exit(&mut game).await;

        assert_eq!(
            shown,
            [
                (OutputStream::Stdout, "[INFO] Setting user: Dev".to_owned()),
                (OutputStream::Stdout, "OpenAL initialized.".to_owned()),
                (
                    OutputStream::Stderr,
                    "<log4j:Event is left alone on standard error".to_owned()
                ),
            ]
        );
        let kept: Vec<String> = game
            .log()
            .lines()
            .into_iter()
            .map(|line| line.text)
            .collect();
        assert_eq!(kept[0], "[INFO] Setting user: Dev");
    }

    #[tokio::test]
    async fn shows_an_event_the_game_left_open_before_the_exit() {
        let launcher = ScriptedGameLauncher::new().program(
            "java",
            Script::exiting(
                &[r#"<log4j:Event logger="x" level="ERROR" thread="t">"#],
                &[],
                1,
            ),
        );
        let mut game = start_game(&launcher, &command("java")).unwrap();

        let shown = read_until_exit(&mut game).await;

        assert_eq!(shown.len(), 1);
        assert!(shown[0].1.starts_with("<log4j:Event"));
        assert_eq!(
            game.next_event().await,
            Ok(GameEvent::Exited(ExitStatus { code: Some(1) }))
        );
    }

    #[tokio::test]
    async fn writes_what_the_player_sees_to_the_log_file() {
        use launcher_domain::instance::{InstanceId, Timestamp};
        use launcher_domain::log_redaction::Redactor;

        use crate::ports::GameLogStore;
        use crate::testing::InMemoryGameLogs;

        let logs = InMemoryGameLogs::new();
        let id = InstanceId::from_bits(1);
        let writer = logs.create(&id, Timestamp::from_unix_seconds(0)).unwrap();
        let xml = concat!(
            r#"<log4j:Event logger="x" level="INFO" thread="t">"#,
            "<log4j:Message><![CDATA[hello]]></log4j:Message></log4j:Event>"
        );
        let launcher =
            ScriptedGameLauncher::new().program("java", Script::exiting(&[xml], &["oops"], 0));
        let redactor = Redactor::new(Vec::new(), None, "/data");
        let mut game = start_game(&launcher, &command("java"))
            .unwrap()
            .with_log_file(GameLogFile::new(writer, redactor));

        let shown = read_until_exit(&mut game).await;

        let written = logs.files(&id).remove(0).1;
        let seen: Vec<String> = shown.into_iter().map(|(_, text)| text).collect();
        assert_eq!(written, seen);
        assert!(written.iter().any(|line| line.contains("hello")));
    }

    #[tokio::test]
    async fn ends_a_game_when_asked() {
        let launcher = ScriptedGameLauncher::new().program("java", Script::waiting());
        let mut game = start_game(&launcher, &command("java")).unwrap();

        game.kill().await.unwrap();

        assert_eq!(
            game.next_event().await,
            Ok(GameEvent::Exited(ExitStatus { code: None }))
        );
    }

    #[test]
    fn refuses_a_missing_java_program() {
        let launcher = ScriptedGameLauncher::new();
        assert_eq!(
            start_game(&launcher, &command("missing")).err(),
            Some(ProcessError::ExecutableMissing)
        );
    }
}
