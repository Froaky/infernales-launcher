use super::*;

fn parse_str(args: &[&str]) -> Result<Command, UsageError> {
    parse(args.iter().map(ToString::to_string))
}

#[test]
fn shows_help_when_there_are_no_arguments() {
    assert_eq!(parse_str(&[]), Ok(Command::Help));
}

#[test]
fn understands_the_help_flags() {
    assert_eq!(parse_str(&["--help"]), Ok(Command::Help));
    assert_eq!(parse_str(&["-h"]), Ok(Command::Help));
}

#[test]
fn understands_the_version_flag() {
    assert_eq!(parse_str(&["--version"]), Ok(Command::Version));
}

#[test]
fn lists_only_releases_by_default() {
    assert_eq!(
        parse_str(&["versions"]),
        Ok(Command::Versions { all: false })
    );
}

#[test]
fn lists_every_kind_with_the_all_flag() {
    assert_eq!(
        parse_str(&["versions", "--all"]),
        Ok(Command::Versions { all: true })
    );
}

#[test]
fn reads_the_id_of_the_version_to_show() {
    assert_eq!(
        parse_str(&["version", "1.20.1"]),
        Ok(Command::ShowVersion {
            id: VersionId::parse("1.20.1").unwrap()
        })
    );
}

#[test]
fn rejects_a_missing_blank_or_repeated_version_id() {
    assert!(parse_str(&["version"]).is_err());
    assert!(parse_str(&["version", " "]).is_err());
    assert!(parse_str(&["version", "1.20.1", "1.21"]).is_err());
}

#[test]
fn rejects_unknown_commands_and_options() {
    assert!(parse_str(&["launch"]).is_err());
    assert!(parse_str(&["versions", "--nope"]).is_err());
}

fn install(args: &[&str]) -> InstallCommand {
    match parse_str(args) {
        Ok(Command::Install(command)) => command,
        other => panic!("not an install command: {other:?}"),
    }
}

#[test]
fn installs_into_the_standard_folder_by_default() {
    let command = install(&["install", "26.3"]);

    assert_eq!(command.id, VersionId::parse("26.3").unwrap());
    assert_eq!(command.options, InstallOptions::default());
    assert_eq!(command.options.concurrency.get(), 8);
}

#[test]
fn understands_every_install_option_in_any_order() {
    let command = install(&[
        "install",
        "--dry-run",
        "1.7.10",
        "--dir",
        "C:/tmp/h2",
        "--repair",
        "--concurrency",
        "3",
    ]);

    assert_eq!(command.id, VersionId::parse("1.7.10").unwrap());
    assert_eq!(command.options.dir, Some(PathBuf::from("C:/tmp/h2")));
    assert_eq!(command.options.action, InstallAction::DryRun);
    assert_eq!(command.options.verification, Verification::Full);
    assert_eq!(command.options.concurrency.get(), 3);
}

#[test]
fn rejects_incomplete_or_wrong_install_commands() {
    assert!(parse_str(&["install"]).is_err());
    assert!(parse_str(&["install", "26.3", "--dir"]).is_err());
    assert!(parse_str(&["install", "26.3", "--concurrency", "0"]).is_err());
    assert!(parse_str(&["install", "26.3", "--concurrency", "many"]).is_err());
    assert!(parse_str(&["install", "26.3", "1.20.1"]).is_err());
    assert!(parse_str(&["install", "26.3", "--fast"]).is_err());
}

fn play(args: &[&str]) -> PlayCommand {
    match parse_str(args) {
        Ok(Command::Play(command)) => command,
        other => panic!("not a play command: {other:?}"),
    }
}

#[test]
fn plays_with_the_defaults() {
    let command = play(&["play", "--user", "Steve", "--version", "1.12.2"]);

    assert_eq!(command.user.as_str(), "Steve");
    assert_eq!(command.id, VersionId::parse("1.12.2").unwrap());
    assert_eq!(command.dir, None);
    assert_eq!(command.memory, Memory::default());
    assert_eq!(command.action, PlayAction::Launch);
    assert_eq!(command.loader, LoaderKind::Vanilla);
}

#[test]
fn understands_every_play_option_in_any_order() {
    let command = play(&[
        "play",
        "--print-command",
        "--memory",
        "4096",
        "--version",
        "26.3",
        "--dir",
        "C:/tmp/h3",
        "--user",
        "Alex",
    ]);

    assert_eq!(command.memory, Memory::with_maximum(4096).unwrap());
    assert_eq!(command.dir, Some(PathBuf::from("C:/tmp/h3")));
    assert_eq!(command.action, PlayAction::PrintCommand);
}

#[test]
fn a_dry_run_wins_over_printing_the_command() {
    let args = ["play", "--user", "Alex", "--version", "26.3"];
    let both = [&args[..], &["--dry-run", "--print-command"]].concat();
    assert_eq!(play(&both).action, PlayAction::DryRun);
    let reversed = [&args[..], &["--print-command", "--dry-run"]].concat();
    assert_eq!(play(&reversed).action, PlayAction::DryRun);
}

#[test]
fn rejects_incomplete_or_wrong_play_commands() {
    assert!(parse_str(&["play", "--version", "26.3"]).is_err());
    assert!(parse_str(&["play", "--user", "Steve"]).is_err());
    assert!(parse_str(&["play", "--user", "no spaces", "--version", "26.3"]).is_err());
    assert!(
        parse_str(&[
            "play",
            "--user",
            "Steve",
            "--version",
            "26.3",
            "--memory",
            "100"
        ])
        .is_err()
    );
    assert!(
        parse_str(&[
            "play",
            "--user",
            "Steve",
            "--version",
            "26.3",
            "--memory",
            "x"
        ])
        .is_err()
    );
    assert!(parse_str(&["play", "--user", "Steve", "--version", "26.3", "extra"]).is_err());
}

#[test]
fn plays_with_the_loader_that_was_asked_for() {
    let args = ["play", "--user", "Steve", "--version", "1.20.1"];

    let fabric = play(&[&args[..], &["--loader", "fabric"]].concat());
    let vanilla = play(&[&args[..], &["--loader", "vanilla"]].concat());

    assert_eq!(fabric.loader, LoaderKind::Fabric);
    assert_eq!(vanilla.loader, LoaderKind::Vanilla);
}

#[test]
fn rejects_a_loader_that_does_not_exist_or_has_no_name() {
    let args = ["play", "--user", "Steve", "--version", "1.20.1"];

    assert!(parse_str(&[&args[..], &["--loader", "forge"]].concat()).is_err());
    assert!(parse_str(&[&args[..], &["--loader"]].concat()).is_err());
}
