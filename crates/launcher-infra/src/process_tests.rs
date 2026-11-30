use launcher_app::testing::process_contract::{ProcessSubject, check_game_launcher_contract};

use super::*;
use crate::testing::TempDir;

fn command(program: &str, arguments: &[&str], working_directory: &Path) -> LaunchCommand {
    LaunchCommand::new(
        program.to_owned(),
        arguments
            .iter()
            .map(|argument| (*argument).to_owned())
            .collect(),
        working_directory.to_string_lossy().into_owned(),
    )
}

#[cfg(windows)]
fn system_program(name: &str) -> String {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_owned());
    format!(r"{root}\System32\{name}")
}

/// Writes `out` and `err`, exits with 3. Through `cmd`, the redirection goes first so `echo`
/// adds no trailing space.
#[cfg(windows)]
fn talking(folder: &Path) -> LaunchCommand {
    let script = "echo out& 1>&2 echo err& exit 3";
    command(&system_program("cmd.exe"), &["/D", "/C", script], folder)
}

#[cfg(unix)]
fn talking(folder: &Path) -> LaunchCommand {
    let script = "echo out; echo err >&2; exit 3";
    command("/bin/sh", &["-c", script], folder)
}

/// Runs for half a minute unless killed. It is the program itself, not a child of a shell,
/// so killing it closes its output.
#[cfg(windows)]
fn waiting(folder: &Path) -> LaunchCommand {
    command(
        &system_program("PING.EXE"),
        &["-n", "30", "127.0.0.1"],
        folder,
    )
}

#[cfg(unix)]
fn waiting(folder: &Path) -> LaunchCommand {
    command("/bin/sleep", &["30"], folder)
}

#[tokio::test]
async fn honours_the_game_launcher_contract() {
    let dir = TempDir::new();
    let missing = dir.path().join("missing-java");
    let subject = ProcessSubject {
        launcher: TokioGameLauncher,
        talking: talking(dir.path()),
        waiting: waiting(dir.path()),
        missing: command(&missing.to_string_lossy(), &[], dir.path()),
    };

    check_game_launcher_contract(subject).await;
}

#[tokio::test]
async fn creates_the_working_directory_and_refuses_a_folder_as_program() {
    let dir = TempDir::new();
    let game = dir.path().join("instances").join("Steve").join("game");

    let mut process = TokioGameLauncher.start(&talking(&game)).unwrap();
    while !matches!(process.next_event().await, Ok(GameEvent::Exited(_))) {}

    assert!(game.is_dir());
    let folder = command(&dir.path().to_string_lossy(), &[], dir.path());
    assert_eq!(
        TokioGameLauncher.start(&folder).err(),
        Some(ProcessError::ExecutableMissing)
    );
}

#[cfg(unix)]
#[test]
fn refuses_a_program_without_the_execute_permission() {
    let dir = TempDir::new();
    let program = dir.path().join("java");
    std::fs::write(&program, b"#!/bin/sh\n").unwrap();

    let result = TokioGameLauncher.start(&command(&program.to_string_lossy(), &[], dir.path()));

    assert_eq!(result.err(), Some(ProcessError::NotExecutable));
}

async fn lines_of(input: &[u8]) -> Vec<String> {
    let mut reader = LineReader::new(input);
    let mut lines = Vec::new();
    while let Some(line) = reader.next_line().await.unwrap() {
        lines.push(line);
    }
    lines
}

#[tokio::test]
async fn splits_lines_and_drops_their_endings() {
    let lines = lines_of(b"[LWJGL] Version: 2.9.4\r\nSetting user: Steve\nlast").await;
    assert_eq!(
        lines,
        ["[LWJGL] Version: 2.9.4", "Setting user: Steve", "last"]
    );
}

#[tokio::test]
async fn cuts_lines_longer_than_the_limit() {
    let mut input = vec![b'x'; LINE_LIMIT * 3];
    input.extend_from_slice(b"\nnext\n");

    let lines = lines_of(&input).await;

    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].len(), LINE_LIMIT);
    assert_eq!(lines[1], "next");
}

#[tokio::test]
async fn replaces_invalid_utf8() {
    let lines = lines_of(b"caf\xe9\n").await;
    assert_eq!(lines, ["caf\u{fffd}"]);
}

/// The child asks Windows for its console window; with `CREATE_NO_WINDOW` it has none (0),
/// while without the flag it would share the console of the tests or get a new one.
#[cfg(windows)]
#[tokio::test]
async fn starts_the_game_without_a_console_window_on_windows() {
    let dir = TempDir::new();
    let script = "(Add-Type -Name Console -Namespace Probe -PassThru -MemberDefinition \
                  '[DllImport(\"kernel32.dll\")] public static extern IntPtr GetConsoleWindow();')\
                  ::GetConsoleWindow()";
    let powershell = system_program(r"WindowsPowerShell\v1.0\powershell.exe");
    let probe = command(
        &powershell,
        &["-NoProfile", "-NonInteractive", "-Command", script],
        dir.path(),
    );

    let mut process = TokioGameLauncher.start(&probe).unwrap();
    let mut output = Vec::new();
    let status = loop {
        match process.next_event().await.unwrap() {
            GameEvent::Output(line) => output.push(line.text),
            GameEvent::Exited(status) => break status,
        }
    };

    // The same probe started without the flag shows whether this test can tell the
    // difference: it reports a window only when the tests run in a console that has one.
    let control = std::process::Command::new(&powershell)
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .output()
        .unwrap();
    eprintln!(
        "console window without the flag: {}",
        String::from_utf8_lossy(&control.stdout).trim()
    );
    assert_eq!(status.code, Some(0), "{output:?}");
    assert_eq!(output, ["0"], "the game process has a console window");
}
