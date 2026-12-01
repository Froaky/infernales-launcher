//! The complete command that starts the game.

use crate::account::OfflineAccount;
use crate::install::assets::AssetLayout;
use crate::install::layout;
use crate::java_runtime::java_executable;
use crate::version::arguments::{Argument, ArgumentFormat, Arguments};
use crate::version::details::ResolvedVersion;
use crate::version::rules::{Environment, is_allowed};

use super::defaults::{CLASSPATH_PLACEHOLDER, default_jvm_arguments};
use super::offline_services::offline_service_arguments;
use super::variables::{Substituted, Variables};
use super::{
    DisplayMode, GameFolders, LAUNCHER_NAME, LaunchError, LaunchSettings, classpath,
    classpath_separator,
};

/// Feature the version files use to add `--width` and `--height`.
const CUSTOM_RESOLUTION_FEATURE: &str = "has_custom_resolution";
const WIDTH_ARGUMENT: &str = "--width";
const HEIGHT_ARGUMENT: &str = "--height";
const FULLSCREEN_ARGUMENT: &str = "--fullscreen";
/// What replaces a secret argument when the command is shown.
const HIDDEN: &str = "<hidden>";
/// `${version_type}`: the game only shows it in the title when it is not `release`. The
/// version files have a type, but it is cosmetic and the launcher does not keep it.
const VERSION_TYPE: &str = "release";
/// `${user_properties}` of the old format: an empty JSON object for an offline account.
const NO_USER_PROPERTIES: &str = "{}";
/// The value of the logging argument's own placeholder, `${path}`.
const LOGGING_PATH: &str = "path";

/// Everything needed to build the command.
#[derive(Debug, Clone, Copy)]
pub struct LaunchRequest<'a> {
    /// The version, with its inheritance resolved.
    pub version: &'a ResolvedVersion,
    /// The system the game runs on.
    pub environment: &'a Environment,
    /// Who plays.
    pub account: &'a OfflineAccount,
    /// Where the data and the game folders are.
    pub folders: &'a GameFolders,
    /// The player's choices.
    pub settings: &'a LaunchSettings,
    /// How the game finds its assets, read from the asset index.
    pub asset_layout: AssetLayout,
}

/// A program and its arguments, as a list: it is never joined into a shell command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchCommand {
    /// The Java program.
    pub program: String,
    /// The arguments, in order.
    pub arguments: Vec<String>,
    /// The folder the game runs in.
    pub working_directory: String,
    secret_positions: Vec<usize>,
}

impl LaunchCommand {
    /// A command with no secret arguments.
    #[must_use]
    pub fn new(program: String, arguments: Vec<String>, working_directory: String) -> Self {
        Self {
            program,
            arguments,
            working_directory,
            secret_positions: Vec::new(),
        }
    }

    /// The arguments with every one that carries the access token replaced by `<hidden>`,
    /// for showing the command to a person or writing it to a log.
    #[must_use]
    pub fn printable_arguments(&self) -> Vec<&str> {
        self.arguments
            .iter()
            .enumerate()
            .map(|(position, argument)| {
                if self.secret_positions.contains(&position) {
                    HIDDEN
                } else {
                    argument.as_str()
                }
            })
            .collect()
    }
}

/// Builds the command in the order of the official launcher: the JVM arguments of the version
/// (or the defaults, when the version does not set the classpath), the memory, the logging
/// configuration, the main class and the game arguments.
///
/// # Errors
/// Returns [`LaunchError::MissingVariable`] when an argument names a placeholder without a
/// value, and [`LaunchError::UnsafeName`] when a path cannot be built safely.
pub fn build_launch_command(request: &LaunchRequest<'_>) -> Result<LaunchCommand, LaunchError> {
    let environment = with_launch_features(request);
    let variables = variables_for(request)?;
    let version = request.version;
    let mut command = CommandLine::default();
    for template in jvm_templates(&version.arguments, &environment) {
        command.push(variables.substitute(&template)?);
    }
    for property in offline_service_arguments(&version.libraries) {
        command.push_plain(property);
    }
    for memory in request.settings.memory.jvm_arguments() {
        command.push_plain(memory);
    }
    // After the memory, so a version argument never wins over what the player chose.
    for extra in request.settings.jvm_arguments.as_slice() {
        command.push_plain(extra.clone());
    }
    if let Some(logging) = &version.logging {
        let mut with_path = variables.clone();
        let file = layout::log_config(&logging.file_id)?;
        with_path.set(LOGGING_PATH, request.folders.data.join(&file).as_str());
        command.push(with_path.substitute(&logging.argument)?);
    }
    command.push_plain(version.main_class.clone());
    for template in version.arguments.game_for(&environment) {
        command.push(variables.substitute(template)?);
    }
    append_display_arguments(&mut command, request.settings.display);
    let program = java_executable(&version.java.component, &environment.os)?;
    Ok(LaunchCommand {
        program: request.folders.data.join(&program).as_str().to_owned(),
        arguments: command.values,
        working_directory: request.folders.game.as_str().to_owned(),
        secret_positions: command.secret_positions,
    })
}

/// Adds the window arguments the version did not add itself. A modern version adds `--width`
/// and `--height` through the `has_custom_resolution` feature; the old `minecraftArguments`
/// format has no features, and no version file has an argument for the full screen.
fn append_display_arguments(command: &mut CommandLine, display: DisplayMode) {
    let has = |name: &str| command.values.iter().any(|value| value == name);
    let extra: Vec<String> = match display {
        DisplayMode::Window(resolution) if !has(WIDTH_ARGUMENT) => vec![
            WIDTH_ARGUMENT.to_owned(),
            resolution.width().to_string(),
            HEIGHT_ARGUMENT.to_owned(),
            resolution.height().to_string(),
        ],
        DisplayMode::Fullscreen if !has(FULLSCREEN_ARGUMENT) => {
            vec![FULLSCREEN_ARGUMENT.to_owned()]
        }
        DisplayMode::GameDefault | DisplayMode::Window(_) | DisplayMode::Fullscreen => Vec::new(),
    };
    for value in extra {
        command.push_plain(value);
    }
}

/// The system plus the features this launch turns on.
fn with_launch_features(request: &LaunchRequest<'_>) -> Environment {
    let mut environment = request.environment.clone();
    if matches!(request.settings.display, DisplayMode::Window(_)) {
        environment
            .features
            .insert(CUSTOM_RESOLUTION_FEATURE.to_owned());
    }
    environment
}

/// The JVM argument templates of the version, after the defaults when it does not set the
/// classpath itself (the old format, or a modern loader profile over an old version).
fn jvm_templates(arguments: &Arguments, environment: &Environment) -> Vec<String> {
    let own: Vec<String> = arguments
        .jvm_for(environment)
        .into_iter()
        .map(str::to_owned)
        .collect();
    let sets_classpath = arguments.format == ArgumentFormat::Modern
        && own
            .iter()
            .any(|value| value.contains(CLASSPATH_PLACEHOLDER));
    if sets_classpath {
        return own;
    }
    let defaults = default_jvm_arguments();
    selected(&defaults, environment).chain(own).collect()
}

fn selected<'a>(
    arguments: &'a [Argument],
    environment: &'a Environment,
) -> impl Iterator<Item = String> + 'a {
    arguments.iter().flat_map(move |argument| match argument {
        Argument::Plain(value) => vec![value.clone()],
        Argument::Conditional { rules, values } if is_allowed(rules, environment) => values.clone(),
        Argument::Conditional { .. } => Vec::new(),
    })
}

/// The values of every placeholder the version files use.
fn variables_for(request: &LaunchRequest<'_>) -> Result<Variables, LaunchError> {
    let LaunchRequest {
        version,
        environment,
        account,
        folders,
        settings,
        ..
    } = *request;
    let mut variables = Variables::default();
    let uuid = account.uuid().simple();
    variables.set("auth_player_name", account.name().as_str());
    variables.set("auth_uuid", uuid.as_str());
    variables.set_secret("auth_access_token", account.access_token());
    variables.set_secret(
        "auth_session",
        format!("token:{}:{uuid}", account.access_token()),
    );
    variables.set("auth_xuid", "");
    variables.set("clientid", "");
    variables.set("user_type", account.user_type());
    variables.set("user_properties", NO_USER_PROPERTIES);
    variables.set("version_name", version.id.as_str());
    variables.set("version_type", VERSION_TYPE);
    variables.set("game_directory", folders.game.as_str());
    variables.set("launcher_name", LAUNCHER_NAME);
    variables.set("launcher_version", settings.launcher_version.as_str());
    set_folders(&mut variables, request)?;
    set_classpath(&mut variables, version, environment, folders)?;
    if let DisplayMode::Window(resolution) = settings.display {
        variables.set("resolution_width", resolution.width().to_string());
        variables.set("resolution_height", resolution.height().to_string());
    }
    Ok(variables)
}

fn set_folders(variables: &mut Variables, request: &LaunchRequest<'_>) -> Result<(), LaunchError> {
    let data = &request.folders.data;
    let assets_root = data.join(&layout::assets_root()?);
    variables.set("assets_root", assets_root.as_str());
    let index = request.version.asset_index.as_ref();
    let game_assets = match (request.asset_layout, index) {
        (AssetLayout::MapToResources, _) => return Err(LaunchError::UnsupportedAssets),
        (AssetLayout::Virtual, Some(index)) => data.join(&layout::virtual_assets(&index.id)?),
        (AssetLayout::Virtual | AssetLayout::Hashed, _) => assets_root,
    };
    variables.set("game_assets", game_assets.as_str());
    if let Some(index) = index {
        variables.set("assets_index_name", index.id.as_str());
    }
    let natives = layout::natives(&request.version.id)?;
    variables.set("natives_directory", data.join(&natives).as_str());
    variables.set(
        "library_directory",
        data.join(&layout::libraries_root()?).as_str(),
    );
    Ok(())
}

fn set_classpath(
    variables: &mut Variables,
    version: &ResolvedVersion,
    environment: &Environment,
    folders: &GameFolders,
) -> Result<(), LaunchError> {
    let separator = classpath_separator(&environment.os);
    let entries: Vec<String> = classpath(version, environment)?
        .iter()
        .map(|entry| folders.data.join(entry).as_str().to_owned())
        .collect();
    variables.set("classpath", entries.join(&separator.to_string()));
    variables.set("classpath_separator", separator.to_string());
    Ok(())
}

/// The arguments built so far and which of them carry a secret.
#[derive(Default)]
struct CommandLine {
    values: Vec<String>,
    secret_positions: Vec<usize>,
}

impl CommandLine {
    fn push(&mut self, argument: Substituted) {
        if argument.is_secret {
            self.secret_positions.push(self.values.len());
        }
        self.values.push(argument.text);
    }

    fn push_plain(&mut self, argument: String) {
        self.values.push(argument);
    }
}

#[cfg(test)]
#[path = "command_tests.rs"]
mod tests;
