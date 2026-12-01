//! Builders of projects and versions for tests of the mod use cases.

use launcher_domain::integrity::Sha512Hex;
use launcher_domain::loader::LoaderKind;
use launcher_domain::mods::{
    Dependency, DependencyKind, ModFile, ModProject, ModVersion, ModVersionId, ProjectId,
    ReleaseChannel, Side,
};
use launcher_domain::version::VersionId;

use super::FakeSha1;
use crate::ports::Sha512Hasher;

/// The base of every address the builders produce: an allowed host.
pub const CDN: &str = "https://cdn.modrinth.com/data";

/// A project whose id and slug are `slug`.
///
/// # Panics
/// Panics when `slug` is not a valid identifier: it is for tests.
#[must_use]
pub fn project(slug: &str) -> ModProject {
    ModProject {
        id: ProjectId::parse(slug).unwrap_or_else(|_| unreachable!("a test slug: {slug}")),
        slug: slug.to_owned(),
        title: slug.to_uppercase(),
        description: format!("The {slug} mod"),
        icon_url: Some(format!("{CDN}/{slug}/icon.png")),
        downloads: 1_000,
        categories: vec!["optimization".to_owned()],
        client_side: Side::Required,
        server_side: Side::Optional,
    }
}

/// The content the fake source "serves" for the jar of `slug` at `number`.
#[must_use]
pub fn jar_content(slug: &str, number: &str) -> Vec<u8> {
    format!("jar of {slug} {number}").into_bytes()
}

/// The address of the jar of `slug` at `number`.
#[must_use]
pub fn jar_url(slug: &str, number: &str) -> String {
    format!("{CDN}/{slug}/versions/{number}/{slug}-{number}.jar")
}

/// A release of `slug` for 1.20.1 on Fabric, whose file has the SHA-512 and size of
/// [`jar_content`] under the hash of [`FakeSha1`].
///
/// # Panics
/// Panics when `slug` or `number` make an invalid identifier: it is for tests.
#[must_use]
pub fn release(slug: &str, number: &str, dependencies: Vec<Dependency>) -> ModVersion {
    let content = jar_content(slug, number);
    ModVersion {
        id: ModVersionId::parse(&format!("{slug}-{number}"))
            .unwrap_or_else(|_| unreachable!("a test id")),
        project: ProjectId::parse(slug).unwrap_or_else(|_| unreachable!("a test slug")),
        number: number.to_owned(),
        channel: ReleaseChannel::Release,
        game_versions: vec![VersionId::parse("1.20.1").unwrap_or_else(|_| unreachable!())],
        loaders: vec![LoaderKind::Fabric],
        files: vec![ModFile {
            url: jar_url(slug, number),
            file_name: format!("{slug}-{number}.jar"),
            sha512: fake_sha512(&content),
            size: content.len() as u64,
            is_primary: true,
        }],
        dependencies,
        published: format!("2026-01-{number:0>2}"),
    }
}

/// The digest the fake downloader computes for `content`.
#[must_use]
pub fn fake_sha512(content: &[u8]) -> Sha512Hex {
    FakeSha1.sha512(content)
}

/// A dependency of `kind` on the project `slug`.
///
/// # Panics
/// Panics when `slug` is not a valid identifier: it is for tests.
#[must_use]
pub fn dependency(slug: &str, kind: DependencyKind) -> Dependency {
    Dependency {
        project: Some(ProjectId::parse(slug).unwrap_or_else(|_| unreachable!("a test slug"))),
        version: None,
        kind,
    }
}
