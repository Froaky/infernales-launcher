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
