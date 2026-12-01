//! Mod loaders: the kinds there are, the builds of one, and the pure rule that picks one.
//!
//! A mod loader (Fabric today) is installed as a *profile*: a version file that inherits from
//! the Minecraft version and adds the loader's libraries and main class. Its identifier is
//! derived from the loader build and the game version, so an instance only has to remember
//! the build ([`LoaderVersion`]) to know which profile it plays.

use std::fmt;

use crate::version::VersionId;

/// Prefix of the identifier of every Fabric profile (`fabric-loader-<build>-<game version>`).
const FABRIC_PROFILE_PREFIX: &str = "fabric-loader-";
/// Separator between the loader build and the game version in a profile identifier.
const PROFILE_SEPARATOR: char = '-';

/// The build of a mod loader, such as `0.16.10`.
///
/// It is 1 to [`LoaderVersion::MAX_LEN`] characters, all ASCII letters or digits, `.`, `+` or
/// `_`, starting with a letter or a digit. A `-` is refused on purpose: it separates the build
/// from the game version in a profile identifier, and game versions do contain it
/// (`26.4-pre-2`), so the identifier is only unambiguous without it.
///
/// # Examples
///
/// ```
/// use launcher_domain::loader::LoaderVersion;
///
/// assert_eq!(LoaderVersion::parse("0.16.10").unwrap().as_str(), "0.16.10");
/// assert!(LoaderVersion::parse("0.16-beta").is_err());
/// assert!(LoaderVersion::parse("../x").is_err());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LoaderVersion(String);

impl LoaderVersion {
    /// Longest accepted build, in characters.
    pub const MAX_LEN: usize = 32;

    /// Validates `raw`.
    ///
    /// # Errors
    /// Returns [`InvalidLoaderVersion`] when `raw` is empty, too long, starts with a symbol or
    /// has a character outside the accepted ones.
    pub fn parse(raw: &str) -> Result<Self, InvalidLoaderVersion> {
        let starts_well = raw
            .chars()
            .next()
            .is_some_and(|first| first.is_ascii_alphanumeric());
        let is_valid = starts_well
            && raw.len() <= Self::MAX_LEN
            && raw
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '+' | '_'));
        if is_valid {
            Ok(Self(raw.to_owned()))
        } else {
            Err(InvalidLoaderVersion)
        }
    }

    /// The build as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for LoaderVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// The text is not a loader build.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("a loader version is letters, digits and . + _, and starts with a letter or digit")]
pub struct InvalidLoaderVersion;

/// The kinds of loader the launcher knows. Exhaustive on purpose: a new loader must be handled
/// wherever instances are read, written or launched.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LoaderKind {
    /// Minecraft without mods.
    Vanilla,
    /// The Fabric mod loader.
    Fabric,
}

impl LoaderKind {
    /// The kinds that load mods, in the order [`choose_loader`] prefers them.
    pub const MODDED: [LoaderKind; 1] = [LoaderKind::Fabric];

    /// The loader build and game version of a profile identifier of this kind, or `None` when
    /// `id` is not one (a plain Minecraft version is not).
    ///
    /// # Examples
    ///
    /// ```
    /// use launcher_domain::loader::LoaderKind;
    /// use launcher_domain::version::VersionId;
    ///
    /// let id = VersionId::parse("fabric-loader-0.16.10-1.21.1").unwrap();
    /// let (build, game) = LoaderKind::Fabric.parse_profile_id(&id).unwrap();
    /// assert_eq!((build.as_str(), game.as_str()), ("0.16.10", "1.21.1"));
    /// assert!(LoaderKind::Fabric.parse_profile_id(&VersionId::parse("1.21.1").unwrap()).is_none());
    /// ```
    #[must_use]
    pub fn parse_profile_id(self, id: &VersionId) -> Option<(LoaderVersion, VersionId)> {
        let prefix = self.profile_prefix()?;
        let rest = id.as_str().strip_prefix(prefix)?;
        let (build, game) = rest.split_once(PROFILE_SEPARATOR)?;
        Some((
            LoaderVersion::parse(build).ok()?,
            VersionId::parse(game).ok()?,
        ))
    }

    /// The identifier of the profile of build `loader` over `game`; `None` for
    /// [`LoaderKind::Vanilla`], which has none.
    #[must_use]
    pub fn profile_id(self, game: &VersionId, loader: &LoaderVersion) -> Option<VersionId> {
        let prefix = self.profile_prefix()?;
        Some(VersionId::derived(format!(
            "{prefix}{loader}{PROFILE_SEPARATOR}{game}"
        )))
    }

    /// The short name the player and the files use for this kind: `vanilla`, `fabric`.
    #[must_use]
    pub fn slug(self) -> &'static str {
        match self {
            Self::Vanilla => "vanilla",
            Self::Fabric => "fabric",
        }
    }

    /// The kind named `slug`, as [`LoaderKind::slug`] writes it.
    #[must_use]
    pub fn from_slug(slug: &str) -> Option<Self> {
        [Self::Vanilla, Self::Fabric]
            .into_iter()
            .find(|kind| kind.slug() == slug)
    }

    fn profile_prefix(self) -> Option<&'static str> {
        match self {
            Self::Vanilla => None,
            Self::Fabric => Some(FABRIC_PROFILE_PREFIX),
        }
    }
}

/// One build of a loader, as its metadata service lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoaderBuild {
    /// The build.
    pub version: LoaderVersion,
    /// Whether its publisher marks it as a stable release.
    pub is_stable: bool,
}

/// The build to install when the player does not choose one: the newest stable one. `builds`
/// must be listed newest first, as the loader services do (see the `ModLoaderInstaller` port).
#[must_use]
pub fn latest_stable_build(builds: &[LoaderBuild]) -> Option<&LoaderBuild> {
    builds.iter().find(|build| build.is_stable)
}

/// What the player wants for a new instance, in their words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoaderWish {
    /// Play without mods.
    NoMods,
    /// Play with mods; the launcher picks the loader ("Elegí por mí").
    Mods,
    /// Play with this loader, which the player named.
    Specific(LoaderKind),
}

/// The loader for `wish` among the `available` ones for `game`. Without mods it is always
/// [`LoaderKind::Vanilla`]; with mods, the first of [`LoaderKind::MODDED`] that is available;
/// a loader the player named is that one when it is available.
///
/// # Errors
/// Returns [`ChooseLoaderError::NoLoaderForVersion`] when the player wants a mod loader and
/// none (or the named one) supports `game`.
///
/// # Examples
///
/// ```
/// use launcher_domain::loader::{LoaderKind, LoaderWish, choose_loader};
/// use launcher_domain::version::VersionId;
///
/// let game = VersionId::parse("1.20.1").unwrap();
/// assert_eq!(
///     choose_loader(LoaderWish::Mods, &game, &[LoaderKind::Fabric]),
///     Ok(LoaderKind::Fabric)
/// );
/// assert!(choose_loader(LoaderWish::Mods, &game, &[]).is_err());
/// ```
pub fn choose_loader(
    wish: LoaderWish,
    game: &VersionId,
    available: &[LoaderKind],
) -> Result<LoaderKind, ChooseLoaderError> {
    match wish {
        LoaderWish::NoMods => Ok(LoaderKind::Vanilla),
        LoaderWish::Specific(LoaderKind::Vanilla) => Ok(LoaderKind::Vanilla),
        LoaderWish::Specific(kind) => Some(kind)
            .filter(|kind| available.contains(kind))
            .ok_or_else(|| ChooseLoaderError::NoLoaderForVersion { game: game.clone() }),
        LoaderWish::Mods => LoaderKind::MODDED
            .into_iter()
            .find(|kind| available.contains(kind))
            .ok_or_else(|| ChooseLoaderError::NoLoaderForVersion { game: game.clone() }),
    }
}

/// Why no loader could be chosen.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ChooseLoaderError {
    /// No mod loader supports the Minecraft version.
    #[error("no mod loader supports Minecraft {game}")]
    NoLoaderForVersion {
        /// The Minecraft version.
        game: VersionId,
    },
}

#[cfg(test)]
#[path = "loader_tests.rs"]
mod tests;
