//! DTOs of mods: search results, plans, what is installed, recipes and removals.
//!
//! The interface only ever sees names, numbers and identifiers. It never receives (or sends)
//! an address or a hash: icons come through `get_mod_icon` as `data:` images, and every
//! install is resolved again by the core from identifiers alone.

use launcher_app::usecases::{
    InstalledModEntry, InstanceModsOverview, ModDetail, ModInstallReport, ModRequest,
    ModSearchResults, RemovalPreview, ReportedMod, UpdateScope,
};
use launcher_domain::mods::recipe::Recipe;
use launcher_domain::mods::search::SortOrder;
use launcher_domain::mods::{
    ExternalMod, InstallReason, InstalledMod, ModInstallPlan, ModProject, ModVersion, PlanAction,
    PlanEntry, ProjectId, ReleaseChannel, RemovalPlan, Side, SkipReason, SkippedMod,
};
use launcher_domain::settings::Language;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::error::UiError;

/// How search results are ordered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub enum ModSortDto {
    /// The best match of the text first.
    Relevance,
    /// The most downloaded first.
    Downloads,
    /// The most followed first.
    Follows,
    /// The most recently published first.
    Newest,
    /// The most recently updated first.
    Updated,
}

impl From<ModSortDto> for SortOrder {
    fn from(order: ModSortDto) -> Self {
        match order {
            ModSortDto::Relevance => Self::Relevance,
            ModSortDto::Downloads => Self::Downloads,
            ModSortDto::Follows => Self::Follows,
            ModSortDto::Newest => Self::Newest,
            ModSortDto::Updated => Self::Updated,
        }
    }
}

/// What the player typed and how they want the page.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct ModQueryDto {
    /// Words to look for; may be empty to list the best mods.
    pub text: String,
    /// The order of the results.
    pub order: ModSortDto,
    /// How many results to skip: the page starts here.
    pub offset: u32,
    /// How many results to return (at most 50).
    pub limit: u32,
}

/// Whether a mod runs on one side of the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub enum ModSideDto {
    /// It needs this side.
    Required,
    /// It works with or without this side.
    Optional,
    /// It does nothing on this side.
    Unsupported,
    /// The source does not say.
    Unknown,
}

impl From<Side> for ModSideDto {
    fn from(side: Side) -> Self {
        match side {
            Side::Required => Self::Required,
            Side::Optional => Self::Optional,
            Side::Unsupported => Self::Unsupported,
            Side::Unknown => Self::Unknown,
        }
    }
}

/// A mod as the interface shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct ModProjectDto {
    /// The identifier every command takes.
    pub id: String,
    /// The short name of the mod.
    pub slug: String,
    /// The name to show.
    pub title: String,
    /// One or two sentences about the mod.
    pub description: String,
    /// How many times it was downloaded.
    #[ts(type = "number")]
    pub downloads: u64,
    /// Categories as the source names them.
    pub categories: Vec<String>,
    /// Whether it runs on the client.
    pub client_side: ModSideDto,
    /// Whether it runs on a server.
    pub server_side: ModSideDto,
    /// Whether it has an icon: ask for it with `get_mod_icon`.
    pub has_icon: bool,
}

impl From<&ModProject> for ModProjectDto {
    fn from(project: &ModProject) -> Self {
        Self {
            id: project.id.to_string(),
            slug: project.slug.clone(),
            title: project.title.clone(),
            description: project.description.clone(),
            downloads: project.downloads,
            categories: project.categories.clone(),
            client_side: project.client_side.into(),
            server_side: project.server_side.into(),
            has_icon: project.icon_url.is_some(),
        }
    }
}

/// A page of results.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct ModSearchResultsDto {
    /// The mods of the page.
    pub hits: Vec<ModProjectDto>,
    /// How many mods match in total.
    #[ts(type = "number")]
    pub total: u64,
    /// Where this page starts.
    pub offset: u32,
    /// The identifiers of the hits that are already installed in the instance.
    pub installed: Vec<String>,
}

impl From<ModSearchResults> for ModSearchResultsDto {
    fn from(results: ModSearchResults) -> Self {
        Self {
            hits: results.page.hits.iter().map(ModProjectDto::from).collect(),
            total: results.page.total,
            offset: results.page.offset,
            installed: results.installed.iter().map(ToString::to_string).collect(),
        }
    }
}

/// How ready a version is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub enum ModChannelDto {
    /// Meant for everyone.
    Release,
    /// Testing.
    Beta,
    /// Early and unstable.
    Alpha,
}

/// A version of a mod, with the size that would be downloaded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct ModVersionDto {
    /// The identifier of the version.
    pub id: String,
    /// The number the author gave it.
    pub number: String,
    /// How ready it is.
    pub channel: ModChannelDto,
    /// Bytes to download.
    #[ts(type = "number")]
    pub size: u64,
}

fn version_dto(version: &ModVersion, size: u64) -> ModVersionDto {
    ModVersionDto {
        id: version.id.to_string(),
        number: version.number.clone(),
        channel: match version.channel {
            ReleaseChannel::Release => ModChannelDto::Release,
            ReleaseChannel::Beta => ModChannelDto::Beta,
            ReleaseChannel::Alpha => ModChannelDto::Alpha,
        },
        size,
    }
}

/// Why a mod is in the instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub enum ModReasonDto {
    /// The player asked for it.
    Chosen,
    /// Another mod needs it.
    Dependency,
}

impl From<InstallReason> for ModReasonDto {
    fn from(reason: InstallReason) -> Self {
        match reason {
            InstallReason::Chosen => Self::Chosen,
            InstallReason::Dependency => Self::Dependency,
        }
    }
}

/// A mod Infernales installed in an instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct InstalledModDto {
    /// The project identifier.
    pub project_id: String,
    /// The short name of the project.
    pub slug: String,
    /// The name to show.
    pub title: String,
    /// The number of the installed version.
    pub version_number: String,
    /// The file in the `mods` folder.
    pub file_name: String,
    /// Its size in bytes.
    #[ts(type = "number")]
    pub size: u64,
    /// Why it is there.
    pub reason: ModReasonDto,
    /// The projects it cannot work without.
    pub requires: Vec<String>,
}

impl From<&InstalledMod> for InstalledModDto {
    fn from(installed: &InstalledMod) -> Self {
        Self {
            project_id: installed.project.to_string(),
            slug: installed.slug.clone(),
            title: installed.title.clone(),
            version_number: installed.version_number.clone(),
            file_name: installed.file_name.to_string(),
            size: installed.size,
            reason: installed.reason.into(),
            requires: installed.requires.iter().map(ToString::to_string).collect(),
        }
    }
}

/// The details of a mod for an instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct ModDetailDto {
    /// The mod.
    pub project: ModProjectDto,
    /// The version that would be installed; `null` when it has nothing for the instance.
    pub version: Option<ModVersionDto>,
    /// What is installed of it; `null` when nothing.
    pub installed: Option<InstalledModDto>,
}

impl From<ModDetail> for ModDetailDto {
    fn from(detail: ModDetail) -> Self {
        let size = |version: &ModVersion| version.installable_file().map_or(0, |file| file.size);
        Self {
            project: (&detail.project).into(),
            version: detail.version.as_ref().map(|v| version_dto(v, size(v))),
            installed: detail.installed.as_ref().map(InstalledModDto::from),
        }
    }
}

/// A mod named in a plan or a removal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct ModRefDto {
    /// The project identifier.
    pub id: String,
    /// The name to show; the identifier when the name is unknown.
    pub title: String,
}

/// What the plan does with a mod.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub enum ModActionDto {
    /// Download and add it.
    Install,
    /// Download this version and remove the older one.
    Replace {
        /// The identifier of the version that is replaced.
        replaces: String,
    },
    /// It is already installed as it is.
    Keep,
}

/// A mod of a plan, compatible with the instance by construction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct ModPlanEntryDto {
    /// The mod.
    pub project: ModProjectDto,
    /// The version to install.
    pub version: ModVersionDto,
    /// Why it is in the plan.
    pub reason: ModReasonDto,
    /// The mods of the plan that need it.
    pub required_by: Vec<ModRefDto>,
    /// What happens to it.
    pub action: ModActionDto,
}

/// Why a mod that was asked for is left out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub enum ModSkipReasonDto {
    /// The source has no such project.
    NotFound,
    /// It has no version for the Minecraft version and loader of the instance.
    NoCompatibleVersion,
    /// A mod it cannot work without has no version for the instance.
    MissingDependency {
        /// The name of the missing mod.
        dependency: String,
    },
    /// It refuses to work with a mod that is installed or in the plan.
    Conflict {
        /// The name of the other mod.
        with: String,
    },
    /// A file is too large, or the plan would download too much.
    TooLarge,
    /// The plan would have too many mods or too long a chain of dependencies.
    LimitExceeded,
}

impl From<&SkipReason> for ModSkipReasonDto {
    fn from(reason: &SkipReason) -> Self {
        match reason {
            SkipReason::NotFound => Self::NotFound,
            SkipReason::NoCompatibleVersion => Self::NoCompatibleVersion,
            SkipReason::MissingDependency { dependency } => Self::MissingDependency {
                dependency: dependency.clone(),
            },
            SkipReason::Conflict { with } => Self::Conflict { with: with.clone() },
            SkipReason::TooLarge => Self::TooLarge,
            SkipReason::LimitExceeded => Self::LimitExceeded,
        }
    }
}

/// A mod that was asked for and is left out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct ModSkippedDto {
    /// The project that was asked for.
    pub project_id: String,
    /// Its name, when it is known.
    pub title: Option<String>,
    /// Why it is left out.
    pub reason: ModSkipReasonDto,
}

impl From<&SkippedMod> for ModSkippedDto {
    fn from(skipped: &SkippedMod) -> Self {
        Self {
            project_id: skipped.project.to_string(),
            title: skipped.title.clone(),
            reason: (&skipped.reason).into(),
        }
    }
}

/// What a request would install: what the "to install" tray shows before the player confirms.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct ModPlanDto {
    /// The mods, each followed by what it needs.
    pub entries: Vec<ModPlanEntryDto>,
    /// The mods asked for and left out, with the reason.
    pub skipped: Vec<ModSkippedDto>,
    /// Bytes the plan downloads.
    #[ts(type = "number")]
    pub download_bytes: u64,
    /// Whether anything would be downloaded.
    pub has_downloads: bool,
}

impl From<&ModInstallPlan> for ModPlanDto {
    fn from(plan: &ModInstallPlan) -> Self {
        let title_of = |project: &ProjectId| {
            plan.entries
                .iter()
                .find(|entry| &entry.project.id == project)
                .map_or_else(|| project.to_string(), |entry| entry.project.title.clone())
        };
        Self {
            entries: plan
                .entries
                .iter()
                .map(|entry| entry_dto(entry, &title_of))
                .collect(),
            skipped: plan.skipped.iter().map(ModSkippedDto::from).collect(),
            download_bytes: plan.download_bytes(),
            has_downloads: plan.has_downloads(),
        }
    }
}

fn entry_dto(entry: &PlanEntry, title_of: &dyn Fn(&ProjectId) -> String) -> ModPlanEntryDto {
    ModPlanEntryDto {
        project: (&entry.project).into(),
        version: version_dto(&entry.version, entry.file.size),
        reason: entry.reason.into(),
        required_by: entry
            .required_by
            .iter()
            .map(|project| ModRefDto {
                id: project.to_string(),
                title: title_of(project),
            })
            .collect(),
        action: match &entry.action {
            PlanAction::Install => ModActionDto::Install,
            PlanAction::Replace { replaces } => ModActionDto::Replace {
                replaces: replaces.to_string(),
            },
            PlanAction::Keep => ModActionDto::Keep,
        },
    }
}

/// What the interface asks to install: projects, or a recipe. Only identifiers.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub enum ModSelectionDto {
    /// These projects.
    Projects {
        /// Their identifiers (id or slug).
        project_ids: Vec<String>,
    },
    /// Every mod of a recipe.
    Recipe {
        /// The identifier of the recipe.
        recipe_id: String,
    },
}

/// Reads the identifiers of projects the interface sent.
///
/// # Errors
/// Returns `mods.invalid_id` when one is not an identifier.
pub fn project_ids(raw: &[String]) -> Result<Vec<ProjectId>, UiError> {
    raw.iter()
        .map(|id| ProjectId::parse(id).map_err(UiError::from))
        .collect()
}

impl ModSelectionDto {
    /// The request of the core.
    ///
    /// # Errors
    /// Returns `mods.invalid_id` when a project identifier is not one.
    pub fn into_request(self) -> Result<ModRequest, UiError> {
        match self {
            Self::Projects { project_ids: ids } => Ok(ModRequest::Projects(project_ids(&ids)?)),
            Self::Recipe { recipe_id } => Ok(ModRequest::Recipe(recipe_id)),
        }
    }
}

/// The request to update installed mods: all of them, or the named ones.
///
/// # Errors
/// Returns `mods.invalid_id` when a project identifier is not one.
pub fn update_request(project_ids_or_all: Option<Vec<String>>) -> Result<ModRequest, UiError> {
    let scope = match project_ids_or_all {
        None => UpdateScope::All,
        Some(ids) => UpdateScope::Projects(project_ids(&ids)?),
    };
    Ok(ModRequest::Updates(scope))
}

/// A mod Infernales installed, and whether its file is still there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct InstalledModEntryDto {
    /// What `mods.json` remembers.
    pub installed: InstalledModDto,
    /// Whether the file is in the `mods` folder.
    pub is_present: bool,
}

/// A jar the player put in the `mods` folder by hand.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct ExternalModDto {
    /// The file name.
    pub name: String,
    /// Its size in bytes.
    #[ts(type = "number")]
    pub size: u64,
}

impl From<&ExternalMod> for ExternalModDto {
    fn from(external: &ExternalMod) -> Self {
        Self {
            name: external.name.clone(),
            size: external.size,
        }
    }
}

/// Everything in the `mods` folder of an instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct InstanceModsDto {
    /// The mods Infernales installed.
    pub installed: Vec<InstalledModEntryDto>,
    /// The jars the player put there by hand: listed, never touched.
    pub external: Vec<ExternalModDto>,
}

impl From<InstanceModsOverview> for InstanceModsDto {
    fn from(overview: InstanceModsOverview) -> Self {
        let entry = |entry: &InstalledModEntry| InstalledModEntryDto {
            installed: (&entry.installed).into(),
            is_present: entry.is_present,
        };
        Self {
            installed: overview.installed.iter().map(entry).collect(),
            external: overview.external.iter().map(ExternalModDto::from).collect(),
        }
    }
}

/// A mod that cannot be removed because others need it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct ModBlockerDto {
    /// The mod to remove.
    pub project: ModRefDto,
    /// What needs it, directly or not.
    pub dependents: Vec<ModRefDto>,
}

/// What removing some mods would do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct ModRemovalPlanDto {
    /// The mods that would be removed.
    pub requested: Vec<ModRefDto>,
    /// Mods still needed by others that stay. While there are any, nothing is removed.
    pub blocked: Vec<ModBlockerDto>,
    /// Dependencies that only the removed mods needed: offered, never removed unasked.
    pub orphans: Vec<ModRefDto>,
    /// Whether the removal can go ahead.
    pub is_allowed: bool,
}

impl From<&RemovalPreview> for ModRemovalPlanDto {
    fn from(preview: &RemovalPreview) -> Self {
        let plan: &RemovalPlan = &preview.plan;
        let reference = |project: &ProjectId| ModRefDto {
            id: project.to_string(),
            title: preview
                .names
                .get(project)
                .cloned()
                .unwrap_or_else(|| project.to_string()),
        };
        Self {
            requested: plan.requested.iter().map(reference).collect(),
            blocked: plan
                .blocked
                .iter()
                .map(|blocker| ModBlockerDto {
                    project: reference(&blocker.project),
                    dependents: blocker.dependents.iter().map(reference).collect(),
                })
                .collect(),
            orphans: plan.orphans.iter().map(reference).collect(),
            is_allowed: plan.is_allowed(),
        }
    }
}

/// A mod of the plan, after an install.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct ReportedModDto {
    /// The project identifier.
    pub project_id: String,
    /// The name to show.
    pub title: String,
    /// The number of the installed version.
    pub version_number: String,
    /// Whether it was downloaded now (`false`: it was already installed as it is).
    pub was_downloaded: bool,
}

impl From<&ReportedMod> for ReportedModDto {
    fn from(reported: &ReportedMod) -> Self {
        Self {
            project_id: reported.project.to_string(),
            title: reported.title.clone(),
            version_number: reported.version_number.clone(),
            was_downloaded: reported.was_downloaded,
        }
    }
}

/// What an install or an update did; it comes with the `completed` event of the operation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct ModInstallReportDto {
    /// Every mod of the plan.
    pub mods: Vec<ReportedModDto>,
    /// The mods asked for and left out, with the reason.
    pub skipped: Vec<ModSkippedDto>,
    /// Bytes downloaded.
    #[ts(type = "number")]
    pub downloaded_bytes: u64,
}

impl From<&ModInstallReport> for ModInstallReportDto {
    fn from(report: &ModInstallReport) -> Self {
        Self {
            mods: report.mods.iter().map(ReportedModDto::from).collect(),
            skipped: report.skipped.iter().map(ModSkippedDto::from).collect(),
            downloaded_bytes: report.downloaded_bytes,
        }
    }
}

/// The result of a removal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct ModRemovalDto {
    /// The projects whose files were deleted.
    pub removed: Vec<String>,
}

/// A text in each language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct LocalizedDto {
    /// Spanish.
    pub es: String,
    /// English.
    pub en: String,
}

/// A mod of a recipe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct RecipeModDto {
    /// The slug of the project.
    pub slug: String,
    /// What it brings, in plain words.
    pub reason: LocalizedDto,
}

/// A recipe: a goal that installs several mods.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct RecipeDto {
    /// The identifier `plan_mod_install` and `install_mods` take.
    pub id: String,
    /// The name to show.
    pub name: LocalizedDto,
    /// What it is for.
    pub description: LocalizedDto,
    /// The mods, in order.
    pub mods: Vec<RecipeModDto>,
}

fn localized(text: &launcher_domain::mods::recipe::Localized) -> LocalizedDto {
    LocalizedDto {
        es: text.in_language(Language::Spanish).to_owned(),
        en: text.in_language(Language::English).to_owned(),
    }
}

impl From<&Recipe> for RecipeDto {
    fn from(recipe: &Recipe) -> Self {
        Self {
            id: recipe.id().to_owned(),
            name: localized(recipe.name()),
            description: localized(recipe.description()),
            mods: recipe
                .mods()
                .iter()
                .map(|entry| RecipeModDto {
                    slug: entry.slug.to_string(),
                    reason: localized(&entry.reason),
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use launcher_domain::integrity::Sha512Hex;
    use launcher_domain::loader::LoaderKind;
    use launcher_domain::mods::{
        Dependency, DependencyKind, InstallReason, InstalledMods, ModFile, ModTarget, ModVersionId,
        Resolution,
    };
    use launcher_domain::version::VersionId;

    use super::*;

    // Built by hand: this package is tested without the `testing` feature of the core.
    fn project(slug: &str) -> ModProject {
        ModProject {
            id: ProjectId::parse(slug).unwrap(),
            slug: slug.to_owned(),
            title: slug.to_uppercase(),
            description: String::new(),
            icon_url: Some(format!("https://cdn.modrinth.com/data/{slug}/icon.png")),
            downloads: 1,
            categories: Vec::new(),
            client_side: Side::Required,
            server_side: Side::Unsupported,
        }
    }

    fn dependency(slug: &str, kind: DependencyKind) -> Dependency {
        Dependency {
            project: Some(ProjectId::parse(slug).unwrap()),
            version: None,
            kind,
        }
    }

    fn release(slug: &str, number: &str, dependencies: Vec<Dependency>) -> ModVersion {
        ModVersion {
            id: ModVersionId::parse(&format!("{slug}-{number}")).unwrap(),
            project: ProjectId::parse(slug).unwrap(),
            number: number.to_owned(),
            channel: ReleaseChannel::Release,
            game_versions: vec![VersionId::parse("1.20.1").unwrap()],
            loaders: vec![LoaderKind::Fabric],
            files: vec![ModFile {
                url: format!("https://cdn.modrinth.com/data/{slug}/{number}.jar"),
                file_name: format!("{slug}-{number}.jar"),
                sha512: Sha512Hex::from_bytes([1; 64]),
                size: 100,
                is_primary: true,
            }],
            dependencies,
            published: "2026-01-01".to_owned(),
        }
    }

    fn plan_of_iris() -> ModInstallPlan {
        let target =
            ModTarget::new(VersionId::parse("1.20.1").unwrap(), LoaderKind::Fabric).unwrap();
        let mut resolution = Resolution::new(target, InstalledMods::default());
        let iris = release(
            "iris",
            "1",
            vec![dependency("sodium", DependencyKind::Required)],
        );
        resolution
            .add_root(project("iris"), iris, InstallReason::Chosen)
            .unwrap();
        let need = resolution.next_need().unwrap();
        let sodium = release("sodium", "1", Vec::new());
        resolution
            .supply(&need, project("sodium"), &[sodium])
            .unwrap();
        resolution.into_plan()
    }

    #[test]
    fn a_plan_names_what_is_installed_and_why_without_any_address_or_hash() {
        let dto = ModPlanDto::from(&plan_of_iris());

        let json = serde_json::to_string(&dto).unwrap();

        assert_eq!(dto.entries.len(), 2);
        assert_eq!(dto.entries[1].project.slug, "sodium");
        assert_eq!(dto.entries[1].reason, ModReasonDto::Dependency);
        assert_eq!(dto.entries[1].required_by[0].title, "IRIS");
        assert!(dto.has_downloads);
        for secret in ["https://", "cdn.modrinth.com", "sha512", "icon_url", "url"] {
            assert!(
                !json.contains(secret),
                "{secret} must not reach the interface: {json}"
            );
        }
    }

    #[test]
    fn a_project_says_whether_it_has_an_icon_but_never_where_it_is() {
        let dto = ModProjectDto::from(&project("sodium"));

        assert!(dto.has_icon);
        assert!(!serde_json::to_string(&dto).unwrap().contains("icon_url"));
    }

    #[test]
    fn reads_what_the_interface_sends_as_identifiers_only() {
        let projects: ModSelectionDto =
            serde_json::from_str(r#"{"kind":"projects","project_ids":["iris","AANobbMI"]}"#)
                .unwrap();
        let recipe: ModSelectionDto =
            serde_json::from_str(r#"{"kind":"recipe","recipe_id":"shaders"}"#).unwrap();

        assert!(matches!(projects.into_request(), Ok(ModRequest::Projects(ids)) if ids.len() == 2));
        assert_eq!(
            recipe.into_request(),
            Ok(ModRequest::Recipe("shaders".to_owned()))
        );
    }

    #[test]
    fn refuses_an_identifier_that_could_be_anything_else() {
        let hostile = ModSelectionDto::Projects {
            project_ids: vec!["../../etc".to_owned()],
        };

        let result = hostile.into_request();

        assert_eq!(result.unwrap_err().code, "mods.invalid_id");
        assert!(update_request(Some(vec!["a/b".to_owned()])).is_err());
        assert_eq!(
            update_request(None),
            Ok(ModRequest::Updates(UpdateScope::All))
        );
    }

    #[test]
    fn a_selection_cannot_carry_an_address_or_a_hash() {
        let attempt = r#"{"kind":"projects","project_ids":["iris"],"url":"https://evil.example/x.jar","sha512":"00"}"#;

        // Unknown fields are ignored: they are never read, so they cannot steer an install.
        let selection: ModSelectionDto = serde_json::from_str(attempt).unwrap();

        assert!(
            matches!(selection, ModSelectionDto::Projects { ref project_ids } if project_ids == &["iris".to_owned()])
        );
    }
}
