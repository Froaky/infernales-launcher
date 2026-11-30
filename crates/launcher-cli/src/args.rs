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
#[path = "args_tests.rs"]
mod tests;
