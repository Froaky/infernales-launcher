//! [`GameLauncher`] over `tokio::process`.
//!
//! The program and its arguments are passed as a list (never through a shell). Standard
//! output and error are read line by line, each line capped at [`LINE_LIMIT`] bytes, so a
//! process that never writes a line break cannot make the launcher use unbounded memory.
//! On Windows the process is created without a console window (`CREATE_NO_WINDOW`), so the
//! desktop app does not open one; its output is still captured through the pipes.

use std::path::Path;
use std::process::Stdio;

use launcher_app::ports::{
    ExitStatus, GameEvent, GameLauncher, GameProcess, OutputLine, OutputStream, ProcessError,
};
use launcher_domain::launch::LaunchCommand;
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::process::{Child, ChildStderr, ChildStdout, Command};

/// Longest line kept, in bytes; the rest of a longer line is dropped.
pub const LINE_LIMIT: usize = 16 * 1024;

/// `CREATE_NO_WINDOW` from the Windows API: the process gets no console window.
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Starts the game with `tokio::process`.
#[derive(Debug, Clone, Copy, Default)]
pub struct TokioGameLauncher;

impl GameLauncher for TokioGameLauncher {
    type Process = TokioGameProcess;

    fn start(&self, command: &LaunchCommand) -> Result<TokioGameProcess, ProcessError> {
        check_executable(Path::new(&command.program))?;
        std::fs::create_dir_all(&command.working_directory)
            .map_err(|_| ProcessError::StartFailed)?;
        let mut child = build(command)
            .spawn()
            .map_err(|_| ProcessError::StartFailed)?;
        let stdout = child.stdout.take().ok_or(ProcessError::StartFailed)?;
        let stderr = child.stderr.take().ok_or(ProcessError::StartFailed)?;
        Ok(TokioGameProcess {
            child,
            stdout: LineReader::new(stdout),
            stderr: LineReader::new(stderr),
            exit: None,
        })
    }
}

fn build(command: &LaunchCommand) -> Command {
    let mut process = Command::new(&command.program);
    process
        .args(&command.arguments)
        .current_dir(&command.working_directory)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(windows)]
    process.creation_flags(CREATE_NO_WINDOW);
    process
}

/// The program must be an existing file, and executable on systems with that permission.
fn check_executable(program: &Path) -> Result<(), ProcessError> {
    let metadata = std::fs::metadata(program).map_err(|_| ProcessError::ExecutableMissing)?;
    if !metadata.is_file() {
        return Err(ProcessError::ExecutableMissing);
    }
    if is_executable(&metadata) {
        Ok(())
    } else {
        Err(ProcessError::NotExecutable)
    }
}

#[cfg(unix)]
fn is_executable(metadata: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    metadata.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn is_executable(_metadata: &std::fs::Metadata) -> bool {
    true
}

/// The running game.
#[derive(Debug)]
pub struct TokioGameProcess {
    child: Child,
    stdout: LineReader<ChildStdout>,
    stderr: LineReader<ChildStderr>,
    exit: Option<ExitStatus>,
}

impl TokioGameProcess {
    async fn next(&mut self) -> Result<GameEvent, ProcessError> {
        loop {
            if let Some(exit) = self.exit {
                return Ok(GameEvent::Exited(exit));
            }
            if !self.stdout.is_open && !self.stderr.is_open {
                let status = self.child.wait().await.map_err(|_| ProcessError::Io)?;
                self.exit = Some(ExitStatus {
                    code: status.code(),
                });
                continue;
            }
            // Both readers keep their partial line in themselves, so whichever loses the race
            // loses nothing.
            let (stream, line) = tokio::select! {
                line = self.stdout.next_line(), if self.stdout.is_open => {
                    (OutputStream::Stdout, line)
                }
                line = self.stderr.next_line(), if self.stderr.is_open => {
                    (OutputStream::Stderr, line)
                }
            };
            if let Some(text) = line.map_err(|_| ProcessError::Io)? {
                return Ok(GameEvent::Output(OutputLine { stream, text }));
            }
        }
    }

    fn end(&mut self) -> Result<(), ProcessError> {
        if self.exit.is_some() {
            return Ok(());
        }
        match self.child.start_kill() {
            Ok(()) => Ok(()),
            // A process that already ended is what was asked for.
            Err(_) if matches!(self.child.try_wait(), Ok(Some(_))) => Ok(()),
            Err(_) => Err(ProcessError::Io),
        }
    }
}

impl GameProcess for TokioGameProcess {
    fn next_event(&mut self) -> impl Future<Output = Result<GameEvent, ProcessError>> + Send {
        self.next()
    }

    fn kill(&mut self) -> impl Future<Output = Result<(), ProcessError>> + Send {
        std::future::ready(self.end())
    }
}

/// Reads lines from a pipe, keeping at most [`LINE_LIMIT`] bytes of each.
#[derive(Debug)]
struct LineReader<R> {
    reader: BufReader<R>,
    pending: Vec<u8>,
    is_open: bool,
}

impl<R: AsyncRead + Unpin> LineReader<R> {
    fn new(reader: R) -> Self {
        Self {
            reader: BufReader::new(reader),
            pending: Vec::new(),
            is_open: true,
        }
    }

    /// The next complete line, or the last unfinished one when the pipe closes, or `None`
    /// once it is closed. Cancel-safe: nothing is consumed between an await and the copy.
    async fn next_line(&mut self) -> std::io::Result<Option<String>> {
        loop {
            let available = self.reader.fill_buf().await?;
            if available.is_empty() {
                self.is_open = false;
                return Ok((!self.pending.is_empty()).then(|| self.take_line()));
            }
            let (part, consumed, is_complete) = match available.iter().position(|b| *b == b'\n') {
                Some(end) => (&available[..end], end + 1, true),
                None => (available, available.len(), false),
            };
            let room = LINE_LIMIT.saturating_sub(self.pending.len());
            self.pending
                .extend_from_slice(&part[..part.len().min(room)]);
            self.reader.consume(consumed);
            if is_complete {
                return Ok(Some(self.take_line()));
            }
        }
    }

    fn take_line(&mut self) -> String {
        if self.pending.last() == Some(&b'\r') {
            self.pending.pop();
        }
        let text = String::from_utf8_lossy(&self.pending).into_owned();
        self.pending.clear();
        text
    }
}

#[cfg(test)]
#[path = "process_tests.rs"]
mod tests;
