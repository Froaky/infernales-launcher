//! Parsing of the command line into a [`Command`]. Pure, so it is easy to test.

use std::num::NonZeroUsize;
use std::path::PathBuf;

use launcher_app::usecases::{DEFAULT_CONCURRENCY, Verification};
use launcher_domain::version::VersionId;

/// What the user asked the CLI to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Print the usage text.
    Help,
    /// Print the CLI version.
    Version,
    /// List the available game versions. `all` includes snapshots and historical versions.
    Versions { all: bool },
    /// Resolve one game version and print a summary of it.
    ShowVersion { id: VersionId },
    /// Install the files of one game version.
    Install(InstallCommand),
}

/// What `install` should do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallCommand {
    /// The version to install.
    pub id: VersionId,
    /// How to install it.
    pub options: InstallOptions,
}

/// The options of `install`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallOptions {
    /// The data folder; the system's standard one when absent.
    pub dir: Option<PathBuf>,
    /// Whether to download or only print the plan.
    pub action: InstallAction,
    /// How files already on disk are checked.
    pub verification: Verification,
    /// Most downloads at once.
    pub concurrency: NonZeroUsize,
}

impl Default for InstallOptions {
    fn default() -> Self {
        Self {
            dir: None,
            action: InstallAction::Download,
            verification: Verification::Quick,
            concurrency: DEFAULT_CONCURRENCY,
        }
    }
}

/// Whether `install` downloads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallAction {
    /// Download what is missing.
    Download,
    /// Only print what would be downloaded (`--dry-run`).
    DryRun,
}

/// The arguments could not be understood.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageError(pub String);

/// Parses the arguments that follow the program name.
pub fn parse<I>(args: I) -> Result<Command, UsageError>
where
    I: IntoIterator<Item = String>,
{
    let mut args = args.into_iter();
    match args.next().as_deref() {
        None | Some("help" | "--help" | "-h") => Ok(Command::Help),
        Some("--version" | "-V") => Ok(Command::Version),
        Some("versions") => parse_versions(args),
        Some("version") => parse_show_version(args),
        Some("install") => parse_install(args),
        Some(other) => Err(UsageError(format!("unknown command `{other}`"))),
    }
}

fn parse_versions(args: impl Iterator<Item = String>) -> Result<Command, UsageError> {
    let mut all = false;
    for arg in args {
        match arg.as_str() {
            "--all" => all = true,
            other => return Err(UsageError(format!("unknown option `{other}`"))),
        }
    }
    Ok(Command::Versions { all })
}

fn parse_show_version(mut args: impl Iterator<Item = String>) -> Result<Command, UsageError> {
    let raw = args
        .next()
        .ok_or_else(|| UsageError("missing the version id".to_owned()))?;
    if let Some(extra) = args.next() {
        return Err(UsageError(format!("unexpected argument `{extra}`")));
    }
    let id = VersionId::parse(&raw).map_err(|error| UsageError(error.to_string()))?;
    Ok(Command::ShowVersion { id })
}

fn parse_install(mut args: impl Iterator<Item = String>) -> Result<Command, UsageError> {
    let mut id = None;
    let mut options = InstallOptions::default();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--dir" => options.dir = Some(PathBuf::from(value_of("--dir", args.next())?)),
            "--dry-run" => options.action = InstallAction::DryRun,
            "--repair" => options.verification = Verification::Full,
            "--concurrency" => options.concurrency = parse_concurrency(args.next())?,
            option if option.starts_with('-') => {
                return Err(UsageError(format!("unknown option `{option}`")));
            }
            raw if id.is_none() => {
                id = Some(VersionId::parse(raw).map_err(|error| UsageError(error.to_string()))?);
            }
            extra => return Err(UsageError(format!("unexpected argument `{extra}`"))),
        }
    }
    let id = id.ok_or_else(|| UsageError("missing the version id".to_owned()))?;
    Ok(Command::Install(InstallCommand { id, options }))
}

fn value_of(option: &str, value: Option<String>) -> Result<String, UsageError> {
    value.ok_or_else(|| UsageError(format!("`{option}` needs a value")))
}

fn parse_concurrency(value: Option<String>) -> Result<NonZeroUsize, UsageError> {
    value_of("--concurrency", value)?
        .parse()
        .map_err(|_| UsageError("`--concurrency` must be a whole number above zero".to_owned()))
}

#[cfg(test)]
mod tests {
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
}
