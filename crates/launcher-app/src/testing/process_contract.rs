//! Contract tests that every [`GameLauncher`] must pass (`AGENTS.md`, section 3, L).

use launcher_domain::launch::LaunchCommand;

use crate::ports::{ExitStatus, GameEvent, GameLauncher, GameProcess, OutputLine, OutputStream};

/// Most events read from one process before the contract gives up, so a broken
/// implementation fails instead of hanging.
const EVENT_LIMIT: usize = 1000;

/// A launcher with three commands to run.
pub struct ProcessSubject<L> {
    /// The launcher under test.
    pub launcher: L,
    /// A program that writes `out` to standard output and `err` to standard error, then
    /// exits with code 3.
    pub talking: LaunchCommand,
    /// A program that runs until it is killed.
    pub waiting: LaunchCommand,
    /// A program that does not exist.
    pub missing: LaunchCommand,
}

/// Runs every rule of the contract against `subject`.
///
/// # Panics
/// When `subject` breaks a rule of the contract.
pub async fn check_game_launcher_contract<L: GameLauncher>(subject: ProcessSubject<L>) {
    reports_every_line_then_the_exit_code(&subject).await;
    ends_a_waiting_process_when_killed(&subject).await;
    let missing = subject.launcher.start(&subject.missing).err();
    assert_eq!(missing, Some(crate::ports::ProcessError::ExecutableMissing));
}

async fn reports_every_line_then_the_exit_code<L: GameLauncher>(subject: &ProcessSubject<L>) {
    let mut process = start(&subject.launcher, &subject.talking);

    let (lines, status) = drain(&mut process).await;

    assert!(
        lines.contains(&line(OutputStream::Stdout, "out")),
        "{lines:?}"
    );
    assert!(
        lines.contains(&line(OutputStream::Stderr, "err")),
        "{lines:?}"
    );
    assert_eq!(status.code, Some(3));
    let again = process.next_event().await;
    assert_eq!(again, Ok(GameEvent::Exited(status)), "the exit repeats");
    assert_eq!(
        process.kill().await,
        Ok(()),
        "killing after the exit is harmless"
    );
}

async fn ends_a_waiting_process_when_killed<L: GameLauncher>(subject: &ProcessSubject<L>) {
    let mut process = start(&subject.launcher, &subject.waiting);

    assert_eq!(process.kill().await, Ok(()));
    let (_, status) = drain(&mut process).await;

    assert_ne!(status.code, Some(0), "a killed process did not succeed");
    assert_eq!(process.kill().await, Ok(()), "killing twice is harmless");
}

fn start<L: GameLauncher>(launcher: &L, command: &LaunchCommand) -> L::Process {
    match launcher.start(command) {
        Ok(process) => process,
        Err(error) => unreachable!("{} could not start: {error}", command.program),
    }
}

/// Reads events until the exit.
async fn drain(process: &mut impl GameProcess) -> (Vec<OutputLine>, ExitStatus) {
    let mut lines = Vec::new();
    for _ in 0..EVENT_LIMIT {
        match process.next_event().await {
            Ok(GameEvent::Output(line)) => lines.push(line),
            Ok(GameEvent::Exited(status)) => return (lines, status),
            Err(error) => unreachable!("the process could not be followed: {error}"),
        }
    }
    unreachable!("the process did not exit after {EVENT_LIMIT} events")
}

fn line(stream: OutputStream, text: &str) -> OutputLine {
    OutputLine {
        stream,
        text: text.to_owned(),
    }
}
