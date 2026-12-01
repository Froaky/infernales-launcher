//! What a mod source publishes: projects, their versions, the files of a version and what a
//! version depends on. Plus the rule that says which version to install.

use crate::integrity::Sha512Hex;
use crate::loader::LoaderKind;
use crate::version::VersionId;

use super::file_name::ModFileName;
use super::ids::{ModVersionId, ProjectId};

/// Whether a mod runs on one side of the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The mod needs this side.
    Required,
    /// The mod works with or without this side.
    Optional,
    /// The mod does nothing on this side.
    Unsupported,
    /// The source does not say.
    Unknown,
}

/// A mod, as the source describes it. Everything here is text for the player: none of it
/// decides what is downloaded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModProject {
    /// The identifier the source uses.
    pub id: ProjectId,
    /// The short name used in addresses and in recipes.
    pub slug: String,
    /// The name to show.
    pub title: String,
    /// One or two sentences about the mod.
    pub description: String,
    /// Address of the icon, if it has one. Only the core ever requests it.
    pub icon_url: Option<String>,
    /// How many times it was downloaded.
    pub downloads: u64,
    /// Categories as the source names them (`optimization`, `decoration`…).
    pub categories: Vec<String>,
    /// Whether it runs on the client (the player's game).
    pub client_side: Side,
    /// Whether it runs on a server.
    pub server_side: Side,
}

/// How ready a version is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ReleaseChannel {
    /// Early and unstable.
    Alpha,
    /// Testing.
    Beta,
    /// Meant for everyone.
    Release,
}

/// How a version relates to another project.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DependencyKind {
    /// It does not work without it: it is installed too.
    Required,
    /// It works better with it. Never installed on its own.
    Optional,
    /// It already carries it inside its jar. Nothing to install.
    Embedded,
    /// It does not work together with it. Reported, never installed together.
    Incompatible,
}

/// A relation of a version with a project (and maybe with one of its versions).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dependency {
    /// The project. Sources may only give a version, in which case this is empty.
    pub project: Option<ProjectId>,
    /// The version the author tested with, when they pinned one.
    pub version: Option<ModVersionId>,
    /// The relation.
    pub kind: DependencyKind,
}

/// One downloadable file of a version, with what is needed to check it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModFile {
    /// Where the source serves it. Kept as data and checked against the allowed hosts when
    /// used.
    pub url: String,
    /// The name the source gave it. Untrusted: [`ModFileName::sanitize`] before using it.
    pub file_name: String,
    /// The SHA-512 the source publishes. A file without one is not installable.
    pub sha512: Sha512Hex,
    /// The size in bytes the source publishes.
    pub size: u64,
    /// Whether the source marks it as the main file of the version.
    pub is_primary: bool,
}

/// One version of a mod.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModVersion {
    /// The identifier the source uses.
    pub id: ModVersionId,
    /// The project it belongs to.
    pub project: ProjectId,
    /// The number the author gave it (`0.5.13`).
    pub number: String,
    /// How ready it is.
    pub channel: ReleaseChannel,
    /// The Minecraft versions it works with.
    pub game_versions: Vec<VersionId>,
    /// The loaders it works with.
    pub loaders: Vec<LoaderKind>,
    /// Its files.
    pub files: Vec<ModFile>,
    /// What it needs, embeds or refuses.
    pub dependencies: Vec<Dependency>,
    /// When it was published, in a format that sorts as text (ISO 8601).
    pub published: String,
}

/// What a mod has to work with: the Minecraft version and the loader of an instance.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ModTarget {
    /// The Minecraft version.
    pub game: VersionId,
    /// The loader. Never [`LoaderKind::Vanilla`]: without a loader there are no mods.
    pub loader: LoaderKind,
}

impl ModTarget {
    /// The target of a game version and a loader, or `None` for vanilla.
    #[must_use]
    pub fn new(game: VersionId, loader: LoaderKind) -> Option<Self> {
        (loader != LoaderKind::Vanilla).then_some(Self { game, loader })
    }
}

impl ModVersion {
    /// Whether the author says it works with `target`.
    #[must_use]
    pub fn is_compatible(&self, target: &ModTarget) -> bool {
        self.game_versions.contains(&target.game) && self.loaders.contains(&target.loader)
    }

    /// The file to install: the primary one if it is a jar, else the first jar. A version
    /// with no jar cannot be installed.
    #[must_use]
    pub fn installable_file(&self) -> Option<&ModFile> {
        let is_jar = |file: &&ModFile| ModFileName::sanitize(&file.file_name).is_ok();
        self.files
            .iter()
            .filter(is_jar)
            .find(|file| file.is_primary)
            .or_else(|| self.files.iter().find(is_jar))
    }

    /// The projects it refuses to work with.
    pub fn incompatible_projects(&self) -> impl Iterator<Item = &ProjectId> {
        self.dependencies
            .iter()
            .filter(|dependency| dependency.kind == DependencyKind::Incompatible)
            .filter_map(|dependency| dependency.project.as_ref())
    }

    /// What it cannot work without. A dependency may name only a version, not its project.
    pub fn required_dependencies(&self) -> impl Iterator<Item = &Dependency> {
        self.dependencies
            .iter()
            .filter(|dependency| dependency.kind == DependencyKind::Required)
    }
}

/// The version to install among `candidates`: only those that work with `target` and have a
/// file that can be installed; the newest release, or, when the project has none for this
/// target, the newest beta, or the newest alpha. Equal dates fall back to the identifier, so
/// the answer never depends on the order the source listed them.
///
/// # Examples
///
/// ```
/// use launcher_domain::mods::select_version;
///
/// assert!(select_version(&[], &launcher_domain::mods::ModTarget::new(
///     launcher_domain::version::VersionId::parse("1.20.1").unwrap(),
///     launcher_domain::loader::LoaderKind::Fabric,
/// ).unwrap()).is_none());
/// ```
#[must_use]
pub fn select_version<'a>(
    candidates: &'a [ModVersion],
    target: &ModTarget,
) -> Option<&'a ModVersion> {
    candidates
        .iter()
        .filter(|version| version.is_compatible(target) && version.installable_file().is_some())
        .max_by(|a, b| (a.channel, &a.published, &a.id).cmp(&(b.channel, &b.published, &b.id)))
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) fn target() -> ModTarget {
        ModTarget::new(VersionId::parse("1.20.1").unwrap(), LoaderKind::Fabric).unwrap()
    }

    pub(crate) fn file(name: &str, primary: bool) -> ModFile {
        ModFile {
            url: format!("https://cdn.modrinth.com/data/x/versions/y/{name}"),
            file_name: name.to_owned(),
            sha512: Sha512Hex::from_bytes([1; 64]),
            size: 1000,
            is_primary: primary,
        }
    }

    pub(crate) fn version(id: &str, channel: ReleaseChannel, published: &str) -> ModVersion {
        ModVersion {
            id: ModVersionId::parse(id).unwrap(),
            project: ProjectId::parse("proj").unwrap(),
            number: id.to_owned(),
            channel,
            game_versions: vec![VersionId::parse("1.20.1").unwrap()],
            loaders: vec![LoaderKind::Fabric],
            files: vec![file("a.jar", true)],
            dependencies: Vec::new(),
            published: published.to_owned(),
        }
    }

    #[test]
    fn vanilla_has_no_mod_target() {
        let game = VersionId::parse("1.20.1").unwrap();
        assert!(ModTarget::new(game.clone(), LoaderKind::Vanilla).is_none());
        assert!(ModTarget::new(game, LoaderKind::Fabric).is_some());
    }

    #[test]
    fn a_version_is_compatible_only_with_its_game_version_and_loader() {
        let mut other_game = version("a", ReleaseChannel::Release, "2026-01-01");
        other_game.game_versions = vec![VersionId::parse("1.19.4").unwrap()];
        let mut other_loader = version("b", ReleaseChannel::Release, "2026-01-01");
        other_loader.loaders = Vec::new();

        assert!(version("c", ReleaseChannel::Release, "2026-01-01").is_compatible(&target()));
        assert!(!other_game.is_compatible(&target()));
        assert!(!other_loader.is_compatible(&target()));
    }

    #[test]
    fn prefers_the_primary_jar_and_ignores_files_that_are_not_jars() {
        let mut v = version("a", ReleaseChannel::Release, "2026-01-01");
        v.files = vec![
            file("a-sources.jar", false),
            file("readme.txt", true),
            file("a.jar", true),
        ];
        assert_eq!(v.installable_file().unwrap().file_name, "a.jar");

        v.files = vec![file("a-sources.jar", false), file("readme.txt", true)];
        assert_eq!(v.installable_file().unwrap().file_name, "a-sources.jar");

        v.files = vec![file("readme.txt", true)];
        assert!(v.installable_file().is_none());
    }

    #[test]
    fn picks_the_newest_release_over_a_newer_beta() {
        let versions = [
            version("old", ReleaseChannel::Release, "2026-01-01T00:00:00Z"),
            version("new", ReleaseChannel::Release, "2026-03-01T00:00:00Z"),
            version("beta", ReleaseChannel::Beta, "2026-06-01T00:00:00Z"),
        ];
        assert_eq!(
            select_version(&versions, &target()).unwrap().id.as_str(),
            "new"
        );
    }

    #[test]
    fn falls_back_to_a_beta_and_then_an_alpha_when_there_is_no_release() {
        let versions = [
            version("alpha", ReleaseChannel::Alpha, "2026-06-01"),
            version("beta", ReleaseChannel::Beta, "2026-01-01"),
        ];
        assert_eq!(
            select_version(&versions, &target()).unwrap().id.as_str(),
            "beta"
        );
        assert_eq!(
            select_version(&versions[..1], &target())
                .unwrap()
                .id
                .as_str(),
            "alpha"
        );
    }

    #[test]
    fn skips_incompatible_and_uninstallable_versions() {
        let mut other_game = version("a", ReleaseChannel::Release, "2026-09-01");
        other_game.game_versions = vec![VersionId::parse("1.21").unwrap()];
        let mut no_jar = version("b", ReleaseChannel::Release, "2026-08-01");
        no_jar.files = vec![file("b.zip", true)];
        let fine = version("c", ReleaseChannel::Release, "2026-01-01");

        let versions = [other_game, no_jar, fine];

        assert_eq!(
            select_version(&versions, &target()).unwrap().id.as_str(),
            "c"
        );
        assert!(select_version(&versions[..2], &target()).is_none());
    }

    #[test]
    fn the_answer_does_not_depend_on_the_order_of_the_list() {
        let a = version("a", ReleaseChannel::Release, "2026-01-01");
        let b = version("b", ReleaseChannel::Release, "2026-01-01");
        let forward = [a.clone(), b.clone()];
        let backward = [b, a];
        assert_eq!(
            select_version(&forward, &target()).map(|v| &v.id),
            select_version(&backward, &target()).map(|v| &v.id)
        );
    }

    #[test]
    fn lists_required_and_incompatible_projects_apart() {
        let dependency = |project: &str, kind| Dependency {
            project: Some(ProjectId::parse(project).unwrap()),
            version: None,
            kind,
        };
        let mut v = version("a", ReleaseChannel::Release, "2026-01-01");
        v.dependencies = vec![
            dependency("req", DependencyKind::Required),
            dependency("opt", DependencyKind::Optional),
            dependency("emb", DependencyKind::Embedded),
            dependency("bad", DependencyKind::Incompatible),
            Dependency {
                project: None,
                version: Some(ModVersionId::parse("v").unwrap()),
                kind: DependencyKind::Required,
            },
        ];
        let incompatible: Vec<_> = v.incompatible_projects().map(ToString::to_string).collect();
        assert_eq!(incompatible, ["bad"]);
        // A dependency that names only a version is still a required one.
        assert_eq!(v.required_dependencies().count(), 2);
    }
}
