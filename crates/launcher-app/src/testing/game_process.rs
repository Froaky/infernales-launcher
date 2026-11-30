//! Fake [`GameLauncher`] that plays a script instead of running a program.

use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, PoisonError};

use launcher_domain::launch::LaunchCommand;

use crate::ports::{
    ExitStatus, GameEvent, GameLauncher, GameProcess, OutputLine, OutputStream, ProcessError,
};

/// What a fake program does: the lines it writes, then how it ends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Script {
    /// Lines written, in order.
    pub lines: Vec<OutputLine>,
    /// The exit code, or `None` for a program that runs until it is killed.
    pub exit_code: Option<i32>,
}

impl Script {
    /// A program that writes `stdout` and `stderr` lines and exits with `code`.
    #[must_use]
    pub fn exiting(stdout: &[&str], stderr: &[&str], code: i32) -> Self {
        let lines = |stream, texts: &[&str]| -> Vec<OutputLine> {
            texts
                .iter()
                .map(|text| OutputLine {
                    stream,
                    text: (*text).to_owned(),
                })
                .collect()
        };
        let mut all = lines(OutputStream::Stdout, stdout);
        all.extend(lines(OutputStream::Stderr, stderr));
        Self {
            lines: all,
            exit_code: Some(code),
        }
    }

    /// A program that writes nothing and runs until it is killed.
    #[must_use]
    pub fn waiting() -> Self {
        Self {
            lines: Vec::new(),
            exit_code: None,
        }
    }
}

/// A [`GameLauncher`] that knows some programs by path and plays their scripts.
#[derive(Debug, Default)]
pub struct ScriptedGameLauncher {
    programs: HashMap<String, Script>,
    started: Mutex<Vec<LaunchCommand>>,
}

impl ScriptedGameLauncher {
    /// A launcher that knows no program.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The same launcher, running `script` for the program at `path`.
    #[must_use]
    pub fn program(mut self, path: &str, script: Script) -> Self {
        self.programs.insert(path.to_owned(), script);
        self
    }

    /// The commands started so far.
    #[must_use]
    pub fn started(&self) -> Vec<LaunchCommand> {
        self.started
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl GameLauncher for ScriptedGameLauncher {
    type Process = ScriptedProcess;

    fn start(&self, command: &LaunchCommand) -> Result<ScriptedProcess, ProcessError> {
        let script = self
            .programs
            .get(&command.program)
            .ok_or(ProcessError::ExecutableMissing)?;
        self.started
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(command.clone());
        Ok(ScriptedProcess {
            pending: script.lines.iter().cloned().collect(),
            exit_code: script.exit_code,
            is_killed: false,
        })
    }
}

/// A process playing a [`Script`].
#[derive(Debug)]
pub struct ScriptedProcess {
    pending: VecDeque<OutputLine>,
    exit_code: Option<i32>,
    is_killed: bool,
}

impl ScriptedProcess {
    fn next(&mut self) -> Result<GameEvent, ProcessError> {
        if self.is_killed {
            return Ok(GameEvent::Exited(ExitStatus { code: None }));
        }
        if let Some(line) = self.pending.pop_front() {
            return Ok(GameEvent::Output(line));
        }
        match self.exit_code {
            Some(code) => Ok(GameEvent::Exited(ExitStatus { code: Some(code) })),
            // A waiting program with nothing more to say: in a real process this call would
            // block until it is killed, which a test can only simulate by killing it first.
            None => Err(ProcessError::Io),
        }
    }
}

impl GameProcess for ScriptedProcess {
    fn next_event(&mut self) -> impl Future<Output = Result<GameEvent, ProcessError>> + Send {
        std::future::ready(self.next())
    }

    fn kill(&mut self) -> impl Future<Output = Result<(), ProcessError>> + Send {
        if self.exit_code.is_none() || !self.pending.is_empty() {
            self.is_killed = true;
        }
        std::future::ready(Ok(()))
    }
}
