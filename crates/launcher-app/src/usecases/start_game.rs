//! Use case: start the game and follow it, keeping its recent output.

use launcher_domain::launch::LaunchCommand;

use crate::game_log::SharedGameLog;
use crate::ports::{GameEvent, GameLauncher, GameProcess, ProcessError};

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
    })
}

/// A started game and the last lines it wrote.
#[derive(Debug)]
pub struct RunningGame<P> {
    process: P,
    log: SharedGameLog,
}

impl<P: GameProcess> RunningGame<P> {
    /// Waits for the next line or the exit. Each line is also kept in [`RunningGame::log`].
    ///
    /// # Errors
    /// Returns [`ProcessError::Io`] when the process cannot be followed.
    pub async fn next_event(&mut self) -> Result<GameEvent, ProcessError> {
        let event = self.process.next_event().await?;
        if let GameEvent::Output(line) = &event {
            self.log.push(line.clone());
        }
        Ok(event)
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
