//! Parsing of the command line into a [`Command`]. Pure, so it is easy to test.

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
}
