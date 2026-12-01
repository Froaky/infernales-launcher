//! Parsing of `infernales-cli mods …`. Pure, so it is easy to test.

use std::path::PathBuf;

use launcher_app::usecases::{ModRequest, UpdateScope};
use launcher_domain::mods::search::SortOrder;
use launcher_domain::mods::{OrphanPolicy, ProjectId};

use crate::args::UsageError;

/// What `mods` should do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModsCommand {
    /// The data folder; the system's standard one when absent.
    pub dir: Option<PathBuf>,
    /// The instance (its identifier or its name), for everything but `recipes`.
    pub instance: Option<String>,
    /// What to do.
    pub action: ModsAction,
}

/// The sub-commands of `mods`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModsAction {
    /// Search Modrinth for mods that work with the instance.
    Search {
        /// The words to look for.
        text: String,
        /// The order of the results.
        order: SortOrder,
        /// Where the page starts.
        offset: u32,
        /// How many results.
        limit: u32,
    },
    /// Show what a request would do, or do it.
    Request {
        /// What to install.
        request: ModRequest,
        /// Whether to only show the plan (`--dry-run`).
        dry_run: bool,
    },
    /// List the mods of the instance.
    List,
    /// Remove mods.
    Remove {
        /// The projects to remove.
        projects: Vec<ProjectId>,
        /// Whether to also remove the dependencies nobody needs any more.
        orphans: OrphanPolicy,
    },
    /// List the recipes.
    Recipes,
}

const DEFAULT_LIMIT: u32 = 10;

/// Parses the arguments that follow `mods`.
///
/// # Errors
/// Returns a [`UsageError`] describing what could not be understood.
pub fn parse(args: impl IntoIterator<Item = String>) -> Result<ModsCommand, UsageError> {
    let mut args = args.into_iter();
    let name = args
        .next()
        .ok_or_else(|| UsageError("`mods` needs a sub-command".to_owned()))?;
    let mut options = Options::default();
    let mut words = Vec::new();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--dir" => options.dir = Some(PathBuf::from(value("--dir", args.next())?)),
            "--instance" => options.instance = Some(value("--instance", args.next())?),
            "--recipe" => options.recipe = Some(value("--recipe", args.next())?),
            "--sort" => options.order = parse_order(&value("--sort", args.next())?)?,
            "--limit" => options.limit = number("--limit", args.next())?,
            "--offset" => options.offset = number("--offset", args.next())?,
            "--dry-run" => options.dry_run = true,
            "--orphans" => options.orphans = OrphanPolicy::Remove,
            option if option.starts_with("--") => {
                return Err(UsageError(format!("unknown option `{option}`")));
            }
            word => words.push(word.to_owned()),
        }
    }
    let action = action_of(&name, &words, &options)?;
    let needs_instance = !matches!(action, ModsAction::Recipes);
    if needs_instance && options.instance.is_none() {
        return Err(UsageError("missing `--instance <id or name>`".to_owned()));
    }
    Ok(ModsCommand {
        dir: options.dir,
        instance: options.instance,
        action,
    })
}

struct Options {
    dir: Option<PathBuf>,
    instance: Option<String>,
    recipe: Option<String>,
    order: SortOrder,
    limit: u32,
    offset: u32,
    dry_run: bool,
    orphans: OrphanPolicy,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            dir: None,
            instance: None,
            recipe: None,
            order: SortOrder::Relevance,
            limit: DEFAULT_LIMIT,
            offset: 0,
            dry_run: false,
            orphans: OrphanPolicy::Keep,
        }
    }
}

fn action_of(name: &str, words: &[String], options: &Options) -> Result<ModsAction, UsageError> {
    match name {
        "search" => Ok(ModsAction::Search {
            text: words.join(" "),
            order: options.order,
            offset: options.offset,
            limit: options.limit,
        }),
        "install" | "plan" => request_of(words, options, name == "plan"),
        "update" => {
            let scope = if words.is_empty() {
                UpdateScope::All
            } else {
                UpdateScope::Projects(projects(words)?)
            };
            Ok(ModsAction::Request {
                request: ModRequest::Updates(scope),
                dry_run: options.dry_run,
            })
        }
        "list" => no_words(words, ModsAction::List),
        "recipes" => no_words(words, ModsAction::Recipes),
        "remove" if words.is_empty() => Err(UsageError("name the projects to remove".to_owned())),
        "remove" => Ok(ModsAction::Remove {
            projects: projects(words)?,
            orphans: options.orphans,
        }),
        other => Err(UsageError(format!("unknown `mods` sub-command `{other}`"))),
    }
}

/// What `install` and `plan` ask for: projects, or one recipe.
fn request_of(
    words: &[String],
    options: &Options,
    only_plan: bool,
) -> Result<ModsAction, UsageError> {
    let request = match (&options.recipe, words.is_empty()) {
        (Some(recipe), true) => ModRequest::Recipe(recipe.clone()),
        (None, false) => ModRequest::Projects(projects(words)?),
        (Some(_), false) => {
            return Err(UsageError(
                "name projects or one `--recipe`, not both".to_owned(),
            ));
        }
        (None, true) => {
            return Err(UsageError(
                "name a project or give `--recipe <id>`".to_owned(),
            ));
        }
    };
    Ok(ModsAction::Request {
        request,
        dry_run: options.dry_run || only_plan,
    })
}

fn no_words(words: &[String], action: ModsAction) -> Result<ModsAction, UsageError> {
    match words.first() {
        Some(extra) => Err(UsageError(format!("unexpected argument `{extra}`"))),
        None => Ok(action),
    }
}

fn projects(words: &[String]) -> Result<Vec<ProjectId>, UsageError> {
    words
        .iter()
        .map(|word| {
            ProjectId::parse(word)
                .map_err(|_| UsageError(format!("`{word}` is not a project identifier")))
        })
        .collect()
}

fn value(option: &str, value: Option<String>) -> Result<String, UsageError> {
    value.ok_or_else(|| UsageError(format!("`{option}` needs a value")))
}

fn number(option: &str, raw: Option<String>) -> Result<u32, UsageError> {
    value(option, raw)?
        .parse()
        .map_err(|_| UsageError(format!("`{option}` must be a whole number")))
}

fn parse_order(raw: &str) -> Result<SortOrder, UsageError> {
    match raw {
        "relevance" => Ok(SortOrder::Relevance),
        "downloads" => Ok(SortOrder::Downloads),
        "follows" => Ok(SortOrder::Follows),
        "newest" => Ok(SortOrder::Newest),
        "updated" => Ok(SortOrder::Updated),
        other => Err(UsageError(format!(
            "`--sort` is relevance, downloads, follows, newest or updated, not `{other}`"
        ))),
    }
}

#[cfg(test)]
#[path = "mods_args_tests.rs"]
mod tests;
