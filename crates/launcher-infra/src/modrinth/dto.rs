//! What Modrinth sends, and its conversion into the domain.
//!
//! Everything here is untrusted. A conversion returns `None` for an item that cannot be
//! understood or verified, and the caller leaves it out: one bad entry never spoils a page.

use launcher_domain::integrity::Sha512Hex;
use launcher_domain::loader::LoaderKind;
use launcher_domain::mods::{
    Dependency, DependencyKind, ModFile, ModProject, ModVersion, ModVersionId, ProjectId,
    ReleaseChannel, Side,
};
use launcher_domain::version::VersionId;
use serde::Deserialize;

/// Longest title kept, in characters.
const MAX_TITLE_CHARS: usize = 120;
/// Longest description kept, in characters.
const MAX_DESCRIPTION_CHARS: usize = 400;
/// Most categories kept for a project.
const MAX_CATEGORIES: usize = 16;

fn cut(text: &str, limit: usize) -> String {
    text.trim().chars().take(limit).collect()
}

fn side(raw: Option<&str>) -> Side {
    match raw {
        Some("required") => Side::Required,
        Some("optional") => Side::Optional,
        Some("unsupported") => Side::Unsupported,
        _ => Side::Unknown,
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct ProjectDto {
    id: String,
    slug: String,
    title: String,
    description: String,
    icon_url: Option<String>,
    downloads: u64,
    #[serde(default)]
    categories: Vec<String>,
    client_side: Option<String>,
    server_side: Option<String>,
}

impl ProjectDto {
    pub fn into_project(self) -> Option<ModProject> {
        Fields {
            id: &self.id,
            slug: &self.slug,
            title: &self.title,
            description: &self.description,
            icon_url: self.icon_url.clone(),
            downloads: self.downloads,
            categories: self.categories,
            client_side: self.client_side.as_deref(),
            server_side: self.server_side.as_deref(),
        }
        .into_project()
    }
}

/// A hit of a search. Its project identifier is `project_id`.
#[derive(Debug, Deserialize)]
struct HitDto {
    project_id: String,
    slug: String,
    title: String,
    description: String,
    icon_url: Option<String>,
    downloads: u64,
    #[serde(default)]
    categories: Vec<String>,
    client_side: Option<String>,
    server_side: Option<String>,
}

/// A page of a search.
#[derive(Debug, Deserialize)]
pub(super) struct SearchDto {
    hits: Vec<HitDto>,
    total_hits: u64,
}

impl SearchDto {
    pub fn total(&self) -> u64 {
        self.total_hits
    }

    pub fn into_projects(self) -> Vec<ModProject> {
        self.hits
            .into_iter()
            .filter_map(|hit| {
                Fields {
                    id: &hit.project_id,
                    slug: &hit.slug,
                    title: &hit.title,
                    description: &hit.description,
                    icon_url: hit.icon_url.clone(),
                    downloads: hit.downloads,
                    categories: hit.categories.clone(),
                    client_side: hit.client_side.as_deref(),
                    server_side: hit.server_side.as_deref(),
                }
                .into_project()
            })
            .collect()
    }
}

/// The fields a project and a search hit have in common.
struct Fields<'a> {
    id: &'a str,
    slug: &'a str,
    title: &'a str,
    description: &'a str,
    icon_url: Option<String>,
    downloads: u64,
    categories: Vec<String>,
    client_side: Option<&'a str>,
    server_side: Option<&'a str>,
}

impl Fields<'_> {
    fn into_project(self) -> Option<ModProject> {
        Some(ModProject {
            id: ProjectId::parse(self.id).ok()?,
            slug: self.slug.to_owned(),
            title: cut(self.title, MAX_TITLE_CHARS),
            description: cut(self.description, MAX_DESCRIPTION_CHARS),
            icon_url: self.icon_url,
            downloads: self.downloads,
            categories: self.categories.into_iter().take(MAX_CATEGORIES).collect(),
            client_side: side(self.client_side),
            server_side: side(self.server_side),
        })
    }
}

#[derive(Debug, Deserialize)]
struct HashesDto {
    sha512: Option<String>,
}

#[derive(Debug, Deserialize)]
struct FileDto {
    hashes: HashesDto,
    url: String,
    filename: String,
    #[serde(default)]
    primary: bool,
    size: u64,
}

impl FileDto {
    /// A file with no SHA-512 cannot be verified, so it is not offered.
    fn into_file(self) -> Option<ModFile> {
        Some(ModFile {
            sha512: Sha512Hex::parse(self.hashes.sha512.as_deref()?).ok()?,
            url: self.url,
            file_name: self.filename,
            size: self.size,
            is_primary: self.primary,
        })
    }
}

#[derive(Debug, Deserialize)]
struct DependencyDto {
    version_id: Option<String>,
    project_id: Option<String>,
    dependency_type: String,
}

impl DependencyDto {
    fn into_dependency(self) -> Option<Dependency> {
        let kind = match self.dependency_type.as_str() {
            "required" => DependencyKind::Required,
            "optional" => DependencyKind::Optional,
            "embedded" => DependencyKind::Embedded,
            "incompatible" => DependencyKind::Incompatible,
            _ => return None,
        };
        let project = self
            .project_id
            .as_deref()
            .and_then(|raw| ProjectId::parse(raw).ok());
        let version = self
            .version_id
            .as_deref()
            .and_then(|raw| ModVersionId::parse(raw).ok());
        // A dependency that names neither a project nor a version says nothing.
        (project.is_some() || version.is_some()).then_some(Dependency {
            project,
            version,
            kind,
        })
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct VersionDto {
    id: String,
    project_id: String,
    version_number: String,
    version_type: String,
    #[serde(default)]
    game_versions: Vec<String>,
    #[serde(default)]
    loaders: Vec<String>,
    #[serde(default)]
    files: Vec<FileDto>,
    #[serde(default)]
    dependencies: Vec<DependencyDto>,
    date_published: String,
}

impl VersionDto {
    pub fn into_version(self) -> Option<ModVersion> {
        let channel = match self.version_type.as_str() {
            "release" => ReleaseChannel::Release,
            "beta" => ReleaseChannel::Beta,
            "alpha" => ReleaseChannel::Alpha,
            _ => return None,
        };
        Some(ModVersion {
            id: ModVersionId::parse(&self.id).ok()?,
            project: ProjectId::parse(&self.project_id).ok()?,
            number: cut(&self.version_number, MAX_TITLE_CHARS),
            channel,
            game_versions: self
                .game_versions
                .iter()
                .filter_map(|raw| VersionId::parse(raw).ok())
                .collect(),
            loaders: self
                .loaders
                .iter()
                .filter_map(|raw| match raw.as_str() {
                    "fabric" => Some(LoaderKind::Fabric),
                    _ => None,
                })
                .collect(),
            files: self
                .files
                .into_iter()
                .filter_map(FileDto::into_file)
                .collect(),
            dependencies: self
                .dependencies
                .into_iter()
                .filter_map(DependencyDto::into_dependency)
                .collect(),
            published: self.date_published,
        })
    }
}
