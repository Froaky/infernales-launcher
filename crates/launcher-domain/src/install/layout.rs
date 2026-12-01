//! Where each installed file goes, relative to the data folder.
//!
//! Follows `docs/PLANIFICACION.md` section 6.5: libraries, assets and version files live under
//! `shared/` so every instance reuses them. Every path is built from a fixed folder and parts
//! that are validated, so no remote name can place a file outside the data folder.

use crate::integrity::Sha1Hex;
use crate::relative_path::{RelativePath, RelativePathError};
use crate::version::VersionId;

/// Libraries shared by every instance.
pub const LIBRARIES: &str = "shared/libraries";
/// Asset index files.
pub const ASSET_INDEXES: &str = "shared/assets/indexes";
/// Asset objects, named by their hash.
pub const ASSET_OBJECTS: &str = "shared/assets/objects";
/// Logging configuration files, as the official launcher places them.
pub const LOG_CONFIGS: &str = "shared/assets/log_configs";
/// One folder per version, with its client jar.
pub const VERSIONS: &str = "shared/versions";
/// One folder per Java runtime component.
pub const RUNTIMES: &str = "shared/runtimes";
/// Every asset: indexes, objects and logging configurations.
pub const ASSETS: &str = "shared/assets";
/// Copies of the assets by name, for the legacy indexes marked `virtual`.
pub const VIRTUAL_ASSETS: &str = "shared/assets/virtual";
/// One folder per instance.
pub const INSTANCES: &str = "instances";
/// Name of the folder of a version where its native libraries are extracted.
const NATIVES_FOLDER: &str = "natives";
/// Name of the folder of an instance where the game keeps its own files.
const GAME_FOLDER: &str = "game";
/// Name of the file that describes an instance, inside its folder.
const INSTANCE_FILE: &str = "instance.json";
/// The chosen accounts, without any token (`docs/PLANIFICACION.md` 6.5).
const ACCOUNTS_FILE: &str = "accounts.json";
/// The settings of the launcher.
const SETTINGS_FILE: &str = "settings.json";
/// The corrections the player made to the detected hardware.
const HARDWARE_FILE: &str = "hardware.json";
/// The options the game writes in its own folder.
const OPTIONS_FILE: &str = "options.txt";
/// Name of the folder of an instance where the launcher keeps the copies taken before tuning.
const TUNING_BACKUPS_FOLDER: &str = "tuning-backups";
/// Name of the folder of an instance where the launcher keeps the logs of each play.
const LOGS_FOLDER: &str = "logs";

/// Name of the file where Infernales remembers the mods it installed in an instance.
const MODS_FILE: &str = "mods.json";
/// Name of the folder of the game where the loader looks for mods.
const MODS_FOLDER: &str = "mods";
/// Where the mods of an install are downloaded and checked before they reach the game.
const MODS_STAGING_FOLDER: &str = "mods-staging";
/// Icons of mods already downloaded, named by project.
pub const MOD_ICONS: &str = "cache/mod-icons";

/// Number of hexadecimal digits of the hash used as the folder of an asset object.
const OBJECT_FOLDER_DIGITS: usize = 2;

/// A name from remote data cannot be used to build a path.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the name {name} cannot be used in a file path")]
pub struct UnsafeName {
    /// The refused name.
    pub name: String,
}

/// `shared/libraries/<path>`.
///
/// # Errors
/// Never in practice: `path` is already sanitised. The result type keeps the layout free of
/// panics.
pub fn library(path: &RelativePath) -> Result<RelativePath, UnsafeName> {
    under(LIBRARIES, path.as_str())
}

/// `shared/versions/<id>/<id>.jar`.
///
/// # Errors
/// Returns [`UnsafeName`] when `id` is not a plain file name (for example `a/b` or `..`).
pub fn client_jar(id: &VersionId) -> Result<RelativePath, UnsafeName> {
    let id = segment(id.as_str())?;
    under(VERSIONS, &format!("{id}/{id}.jar"))
}

/// `shared/assets/indexes/<id>.json`.
///
/// # Errors
/// Returns [`UnsafeName`] when `id` is not a plain file name.
pub fn asset_index(id: &str) -> Result<RelativePath, UnsafeName> {
    let id = segment(id)?;
    under(ASSET_INDEXES, &format!("{id}.json"))
}

/// `shared/assets/objects/<first two digits>/<hash>`.
///
/// # Errors
/// Never in practice: a hash is always made of hexadecimal digits.
pub fn asset_object(hash: Sha1Hex) -> Result<RelativePath, UnsafeName> {
    under(ASSET_OBJECTS, &object_path(hash))
}

/// `<first two digits>/<hash>`, the path of an object both on disk and on Mojang's servers.
#[must_use]
pub fn object_path(hash: Sha1Hex) -> String {
    let hex = hash.to_string();
    let (folder, _) = hex.split_at(OBJECT_FOLDER_DIGITS);
    format!("{folder}/{hex}")
}

/// `shared/assets/log_configs/<file>`.
///
/// # Errors
/// Returns [`UnsafeName`] when `file` is not a plain file name.
pub fn log_config(file: &str) -> Result<RelativePath, UnsafeName> {
    let file = segment(file)?;
    under(LOG_CONFIGS, file.as_str())
}

/// `shared/runtimes/<component>`.
///
/// # Errors
/// Returns [`UnsafeName`] when `component` is not a plain folder name.
pub fn runtime(component: &str) -> Result<RelativePath, UnsafeName> {
    let component = segment(component)?;
    under(RUNTIMES, component.as_str())
}

/// `shared/assets`, the `--assetsDir` of every version that is not legacy.
///
/// # Errors
/// Never in practice: the path is a constant.
pub fn assets_root() -> Result<RelativePath, UnsafeName> {
    constant(ASSETS)
}

/// `shared/assets/virtual/<index>`, the assets folder of a `virtual` index.
///
/// # Errors
/// Returns [`UnsafeName`] when `index` is not a plain folder name.
pub fn virtual_assets(index: &str) -> Result<RelativePath, UnsafeName> {
    let index = segment(index)?;
    under(VIRTUAL_ASSETS, index.as_str())
}

/// `shared/libraries`.
///
/// # Errors
/// Never in practice: the path is a constant.
pub fn libraries_root() -> Result<RelativePath, UnsafeName> {
    constant(LIBRARIES)
}

/// `shared/versions/<id>/natives`, where the native libraries of a version are extracted.
///
/// # Errors
/// Returns [`UnsafeName`] when `id` is not a plain folder name.
pub fn natives(id: &VersionId) -> Result<RelativePath, UnsafeName> {
    let id = segment(id.as_str())?;
    under(VERSIONS, &format!("{id}/{NATIVES_FOLDER}"))
}

/// `instances/<name>/game`, the game folder of an instance (`docs/PLANIFICACION.md` 6.5).
///
/// # Errors
/// Returns [`UnsafeName`] when `name` is not a plain folder name.
pub fn instance_game(name: &str) -> Result<RelativePath, UnsafeName> {
    let name = segment(name)?;
    under(INSTANCES, &format!("{name}/{GAME_FOLDER}"))
}

/// `instances/<name>`, the folder of an instance: its file and its game folder.
///
/// # Errors
/// Returns [`UnsafeName`] when `name` is not a plain folder name.
pub fn instance_folder(name: &str) -> Result<RelativePath, UnsafeName> {
    let name = segment(name)?;
    under(INSTANCES, name.as_str())
}

/// `instances/<name>/logs`, where the logs of each play of an instance are written. It is next
/// to the game folder, not inside it, so duplicating an instance does not copy its logs.
///
/// # Errors
/// Returns [`UnsafeName`] when `name` is not a plain folder name.
pub fn instance_logs(name: &str) -> Result<RelativePath, UnsafeName> {
    let name = segment(name)?;
    under(INSTANCES, &format!("{name}/{LOGS_FOLDER}"))
}

/// `instances/<name>/instance.json`, the description of an instance.
///
/// # Errors
/// Returns [`UnsafeName`] when `name` is not a plain folder name.
pub fn instance_file(name: &str) -> Result<RelativePath, UnsafeName> {
    let name = segment(name)?;
    under(INSTANCES, &format!("{name}/{INSTANCE_FILE}"))
}

/// `instances/<name>/mods.json`: the mods Infernales installed in an instance, and why. It is
/// next to the game folder, so the player cannot confuse it with a mod, and duplicating an
/// instance copies it on purpose (the duplicate keeps knowing which mods are its own).
///
/// # Errors
/// Returns [`UnsafeName`] when `name` is not a plain folder name.
pub fn instance_mods_file(name: &str) -> Result<RelativePath, UnsafeName> {
    let name = segment(name)?;
    under(INSTANCES, &format!("{name}/{MODS_FILE}"))
}

/// `instances/<name>/game/mods`, where the loader looks for mods.
///
/// # Errors
/// Returns [`UnsafeName`] when `name` is not a plain folder name.
pub fn instance_mods(name: &str) -> Result<RelativePath, UnsafeName> {
    let name = segment(name)?;
    under(INSTANCES, &format!("{name}/{GAME_FOLDER}/{MODS_FOLDER}"))
}

/// `instances/<name>/mods-staging`, where mods are downloaded and verified before they move
/// to the game. Outside the game folder, so a half-finished install never shows up there.
///
/// # Errors
/// Returns [`UnsafeName`] when `name` is not a plain folder name.
pub fn instance_mods_staging(name: &str) -> Result<RelativePath, UnsafeName> {
    let name = segment(name)?;
    under(INSTANCES, &format!("{name}/{MODS_STAGING_FOLDER}"))
}

/// `instances/<name>/game/options.txt`, the options of the game, which the game itself writes.
///
/// # Errors
/// Returns [`UnsafeName`] when `name` is not a plain folder name.
pub fn instance_options_file(name: &str) -> Result<RelativePath, UnsafeName> {
    let name = segment(name)?;
    under(INSTANCES, &format!("{name}/{GAME_FOLDER}/{OPTIONS_FILE}"))
}

/// `instances/<name>/tuning-backups`, where the copies of `options.txt` and `instance.json`
/// taken before a configuration change are kept. Next to the game folder, so duplicating an
/// instance does not copy them and the game never sees them.
///
/// # Errors
/// Returns [`UnsafeName`] when `name` is not a plain folder name.
pub fn instance_tuning_backups(name: &str) -> Result<RelativePath, UnsafeName> {
    let name = segment(name)?;
    under(INSTANCES, &format!("{name}/{TUNING_BACKUPS_FOLDER}"))
}

/// `cache/mod-icons/<project>.<extension>`: the icon of a mod, already downloaded.
///
/// # Errors
/// Returns [`UnsafeName`] when `file` is not a plain file name.
pub fn mod_icon(file: &str) -> Result<RelativePath, UnsafeName> {
    let file = segment(file)?;
    under(MOD_ICONS, file.as_str())
}

/// The folder that holds every instance.
///
/// # Errors
/// Never in practice: the path is a constant.
pub fn instances_root() -> Result<RelativePath, UnsafeName> {
    constant(INSTANCES)
}

/// `accounts.json`, the chosen accounts, at the root of the data folder.
///
/// # Errors
/// Never in practice: the path is a constant.
pub fn accounts_file() -> Result<RelativePath, UnsafeName> {
    constant(ACCOUNTS_FILE)
}

/// `settings.json`, the settings of the launcher, at the root of the data folder.
///
/// # Errors
/// Never in practice: the path is a constant.
pub fn settings_file() -> Result<RelativePath, UnsafeName> {
    constant(SETTINGS_FILE)
}

/// `hardware.json`, what the player corrected about the detected hardware, at the root of the
/// data folder.
///
/// # Errors
/// Never in practice: the path is a constant.
pub fn hardware_file() -> Result<RelativePath, UnsafeName> {
    constant(HARDWARE_FILE)
}

fn constant(path: &str) -> Result<RelativePath, UnsafeName> {
    RelativePath::parse(path).map_err(|_| unsafe_name(path))
}

fn segment(name: &str) -> Result<RelativePath, UnsafeName> {
    RelativePath::parse_segment(name).map_err(|_| unsafe_name(name))
}

fn under(folder: &str, rest: &str) -> Result<RelativePath, UnsafeName> {
    RelativePath::parse(&format!("{folder}/{rest}"))
        .map_err(|_: RelativePathError| unsafe_name(rest))
}

fn unsafe_name(name: &str) -> UnsafeName {
    UnsafeName {
        name: name.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HASH: &str = "ed5d8789ed29872ea2ef1c348302b0c55e3f3468";

    #[test]
    fn places_the_client_jar_in_its_version_folder() {
        let id = VersionId::parse("1.20.1").unwrap();
        assert_eq!(
            client_jar(&id).unwrap().as_str(),
            "shared/versions/1.20.1/1.20.1.jar"
        );
    }

    #[test]
    fn refuses_version_ids_that_would_leave_their_folder() {
        for raw in ["../evil", "a/b", "..", "C:evil"] {
            let id = VersionId::parse(raw).unwrap();
            assert!(client_jar(&id).is_err(), "{raw}");
        }
    }

    #[test]
    fn places_asset_objects_under_the_first_two_digits_of_their_hash() {
        let hash = Sha1Hex::parse(HASH).unwrap();
        assert_eq!(
            asset_object(hash).unwrap().as_str(),
            format!("shared/assets/objects/ed/{HASH}")
        );
    }

    #[test]
    fn places_indexes_libraries_and_log_configs() {
        let library_path = RelativePath::parse("org/a/1/a-1.jar").unwrap();
        assert_eq!(
            library(&library_path).unwrap().as_str(),
            "shared/libraries/org/a/1/a-1.jar"
        );
        assert_eq!(
            asset_index("17").unwrap().as_str(),
            "shared/assets/indexes/17.json"
        );
        assert_eq!(
            log_config("client-1.12.xml").unwrap().as_str(),
            "shared/assets/log_configs/client-1.12.xml"
        );
    }

    #[test]
    fn places_natives_runtimes_and_instances() {
        let id = VersionId::parse("1.12.2").unwrap();
        assert_eq!(
            natives(&id).unwrap().as_str(),
            "shared/versions/1.12.2/natives"
        );
        assert_eq!(
            runtime("jre-legacy").unwrap().as_str(),
            "shared/runtimes/jre-legacy"
        );
        assert_eq!(
            instance_game("Survival").unwrap().as_str(),
            "instances/Survival/game"
        );
        assert_eq!(
            virtual_assets("legacy").unwrap().as_str(),
            "shared/assets/virtual/legacy"
        );
        assert!(virtual_assets("..").is_err());
        assert!(instance_game("../x").is_err());
    }

    #[test]
    fn places_the_mods_of_an_instance_and_their_icons() {
        let id = "3f9a0c1d2e4b5a69";
        assert_eq!(
            instance_mods_file(id).unwrap().as_str(),
            "instances/3f9a0c1d2e4b5a69/mods.json"
        );
        assert_eq!(
            instance_mods(id).unwrap().as_str(),
            "instances/3f9a0c1d2e4b5a69/game/mods"
        );
        assert_eq!(
            instance_mods_staging(id).unwrap().as_str(),
            "instances/3f9a0c1d2e4b5a69/mods-staging"
        );
        assert_eq!(
            mod_icon("AANobbMI.webp").unwrap().as_str(),
            "cache/mod-icons/AANobbMI.webp"
        );
        for hostile in ["../x", "a/b", ""] {
            assert!(instance_mods(hostile).is_err());
            assert!(instance_mods_file(hostile).is_err());
            assert!(instance_mods_staging(hostile).is_err());
            assert!(mod_icon(hostile).is_err());
        }
    }

    #[test]
    fn places_the_files_of_an_instance_and_the_accounts() {
        assert_eq!(
            instance_folder("3f9a0c1d2e4b5a69").unwrap().as_str(),
            "instances/3f9a0c1d2e4b5a69"
        );
        assert_eq!(
            instance_file("3f9a0c1d2e4b5a69").unwrap().as_str(),
            "instances/3f9a0c1d2e4b5a69/instance.json"
        );
        assert_eq!(instances_root().unwrap().as_str(), "instances");
        assert_eq!(
            instance_logs("3f9a0c1d2e4b5a69").unwrap().as_str(),
            "instances/3f9a0c1d2e4b5a69/logs"
        );
        assert_eq!(accounts_file().unwrap().as_str(), "accounts.json");
        assert_eq!(settings_file().unwrap().as_str(), "settings.json");
        assert_eq!(hardware_file().unwrap().as_str(), "hardware.json");
        assert_eq!(
            instance_options_file("3f9a0c1d2e4b5a69").unwrap().as_str(),
            "instances/3f9a0c1d2e4b5a69/game/options.txt"
        );
        assert_eq!(
            instance_tuning_backups("3f9a0c1d2e4b5a69")
                .unwrap()
                .as_str(),
            "instances/3f9a0c1d2e4b5a69/tuning-backups"
        );
        assert!(instance_options_file("../x").is_err());
        assert!(instance_tuning_backups("a/b").is_err());
        assert!(instance_logs("../x").is_err());
        for hostile in ["..", "a/b", "C:x", "", "a\\b"] {
            assert!(instance_folder(hostile).is_err(), "{hostile:?}");
            assert!(instance_file(hostile).is_err(), "{hostile:?}");
        }
        assert!(natives(&VersionId::parse("a/b").unwrap()).is_err());
    }

    #[test]
    fn refuses_unsafe_index_and_log_names() {
        assert!(asset_index("../17").is_err());
        assert!(log_config("..").is_err());
        assert!(log_config("a\\b.xml").is_err());
    }
}
