//! Port: running the game as a process and following it.

use std::future::Future;

use launcher_domain::launch::LaunchCommand;

/// Starts the game. The command is passed as a program and a list of arguments, never through
/// a shell.
pub trait GameLauncher: Sync {
    /// The running process.
    type Process: GameProcess;

    /// Checks that the program exists and can be run, and starts it.
    ///
    /// # Errors
    /// Returns a [`ProcessError`] when the program is missing, cannot be run, or the system
    /// refuses to start it.
    fn start(&self, command: &LaunchCommand) -> Result<Self::Process, ProcessError>;
}

/// A running game: its output line by line, its end, and a way to stop it.
pub trait GameProcess: Send {
    /// The next line of output, or the exit once both outputs are closed. After the exit,
    /// every call returns the same exit again.
    ///
    /// # Errors
    /// Returns [`ProcessError::Io`] when the output or the exit cannot be read.
    fn next_event(&mut self) -> impl Future<Output = Result<GameEvent, ProcessError>> + Send;

    /// Ends the process now. Doing it again, or after it exited, is not an error.
    ///
    /// # Errors
    /// Returns [`ProcessError::Io`] when the system refuses to end it.
    fn kill(&mut self) -> impl Future<Output = Result<(), ProcessError>> + Send;
}

/// Which output a line came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputStream {
    /// Standard output.
    Stdout,
    /// Standard error.
    Stderr,
}

/// One line the game wrote, without its line ending.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputLine {
    /// Where it was written.
    pub stream: OutputStream,
    /// The text. Very long lines are cut at a fixed length, and invalid UTF-8 is replaced.
    pub text: String,
}

/// How the process ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExitStatus {
    /// The exit code, absent when the process was ended by a signal.
    pub code: Option<i32>,
}

/// Something that happened to the running game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameEvent {
    /// A line of output.
    Output(OutputLine),
    /// The process ended.
    Exited(ExitStatus),
}

/// Why the game could not be started or followed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ProcessError {
    /// The Java program does not exist.
    #[error("the Java program is missing")]
    ExecutableMissing,
    /// The Java program exists but cannot be run.
    #[error("the Java program cannot be run")]
    NotExecutable,
    /// The system refused to start the process.
    #[error("the game could not be started")]
    StartFailed,
    /// The output or the exit of the process could not be read, or it could not be ended.
    #[error("the game process could not be followed")]
    Io,
}
