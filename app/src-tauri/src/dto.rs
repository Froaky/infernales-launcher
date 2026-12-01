//! Data transfer objects: the shapes the UI sees. TypeScript types are generated from them.

mod account;
mod events;
mod instance;
mod instance_settings;
mod mods;
mod settings;
mod tuning;

pub use account::AccountDto;
pub use events::{
    EventName, GameLogEvent, GameStateDto, GameStateEvent, LogLineDto, OperationFinishedEvent,
    OperationId, OperationOutcomeDto, OperationProgressEvent, StageDto,
};
pub use instance::{
    InstanceDto, InstanceEntryDto, InstanceLimitsDto, LoaderOptionDto, NewInstanceDto,
};
pub use instance_settings::{DisplayDto, InstanceFolderDto, InstanceSettingsDto};
pub use mods::{
    InstanceModsDto, ModDetailDto, ModInstallReportDto, ModPlanDto, ModQueryDto, ModRemovalDto,
    ModRemovalPlanDto, ModSearchResultsDto, ModSelectionDto, RecipeDto, project_ids,
    update_request,
};
pub use settings::SettingsDto;
pub use tuning::{
    HardwareDto, HardwareReportDto, SettingDto, TuningAppliedDto, TuningBackupDto, TuningReportDto,
};

use launcher_domain::version::{VersionKind, VersionSummary};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Release channel of a version, as the UI names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub enum VersionKindDto {
    /// A stable release.
    Release,
    /// A development snapshot.
    Snapshot,
    /// A historical beta.
    OldBeta,
    /// A historical alpha.
    OldAlpha,
}

/// One entry of the version list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct VersionDto {
    /// Version identifier, such as `1.21.4`.
    pub id: String,
    /// Release channel.
    pub kind: VersionKindDto,
}

impl From<VersionKindDto> for VersionKind {
    fn from(kind: VersionKindDto) -> Self {
        match kind {
            VersionKindDto::Release => Self::Release,
            VersionKindDto::Snapshot => Self::Snapshot,
            VersionKindDto::OldBeta => Self::OldBeta,
            VersionKindDto::OldAlpha => Self::OldAlpha,
        }
    }
}

impl From<VersionKind> for VersionKindDto {
    fn from(kind: VersionKind) -> Self {
        match kind {
            VersionKind::Release => Self::Release,
            VersionKind::Snapshot => Self::Snapshot,
            VersionKind::OldBeta => Self::OldBeta,
            VersionKind::OldAlpha => Self::OldAlpha,
        }
    }
}

impl From<VersionSummary> for VersionDto {
    fn from(summary: VersionSummary) -> Self {
        Self {
            id: summary.id.to_string(),
            kind: summary.kind.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use launcher_domain::version::VersionId;

    use super::*;

    #[test]
    fn converts_a_summary_into_a_dto() {
        let summary = VersionSummary {
            id: VersionId::parse("1.21.4").unwrap(),
            kind: VersionKind::Release,
        };

        let dto = VersionDto::from(summary);

        assert_eq!(dto.id, "1.21.4");
        assert_eq!(dto.kind, VersionKindDto::Release);
    }

    #[test]
    fn a_broken_instance_is_tagged_with_its_status() {
        let entry = InstanceEntryDto::Broken {
            id: "0123456789abcdef".to_owned(),
            error: crate::error::UiError::plain("instance.corrupt"),
        };

        let json = serde_json::to_value(&entry).unwrap();

        assert_eq!(json["status"], "broken");
        assert_eq!(json["id"], "0123456789abcdef");
        assert_eq!(json["error"]["code"], "instance.corrupt");
    }

    #[test]
    fn a_readable_instance_is_tagged_ok() {
        let entry = InstanceEntryDto::Ok {
            instance: InstanceDto {
                id: "0123456789abcdef".to_owned(),
                name: "Survival".to_owned(),
                version: "1.7.10".to_owned(),
                loader: instance::LoaderDto::Vanilla,
                loader_version: None,
                memory_mb: 2048,
                jvm_arguments: vec!["-XX:+UseG1GC".to_owned()],
                display: DisplayDto::Window {
                    width: 1280,
                    height: 720,
                },
                created_at: 1,
                last_played: None,
            },
        };

        let json = serde_json::to_value(&entry).unwrap();

        assert_eq!(json["status"], "ok");
        assert_eq!(json["instance"]["loader"], "vanilla");
        assert!(json["instance"]["last_played"].is_null());
        assert_eq!(json["instance"]["jvm_arguments"][0], "-XX:+UseG1GC");
        assert_eq!(
            json["instance"]["display"],
            serde_json::json!({ "mode": "window", "width": 1280, "height": 720 })
        );
    }

    fn instance_with(
        loader: launcher_domain::instance::Loader,
    ) -> launcher_domain::instance::Instance {
        use launcher_domain::instance::{Instance, InstanceId, InstanceName, Timestamp};
        use launcher_domain::launch::{DisplayMode, JvmArguments, Memory};
        use launcher_domain::version::VersionId;

        Instance {
            id: InstanceId::from_bits(1),
            name: InstanceName::parse("Mods").unwrap(),
            version: VersionId::parse("1.20.1").unwrap(),
            loader,
            memory: Memory::default(),
            jvm_arguments: JvmArguments::default(),
            display: DisplayMode::GameDefault,
            created_at: Timestamp::from_unix_seconds(1),
            last_played: None,
        }
    }

    #[test]
    fn a_fabric_instance_carries_its_loader_build() {
        use launcher_domain::instance::Loader;
        use launcher_domain::loader::LoaderVersion;

        let fabric = Loader::Fabric {
            loader_version: LoaderVersion::parse("0.20.1").unwrap(),
        };

        let json = serde_json::to_value(InstanceDto::from(instance_with(fabric))).unwrap();

        assert_eq!(json["loader"], "fabric");
        assert_eq!(json["loader_version"], "0.20.1");
        let vanilla = instance_with(Loader::Vanilla);
        let json = serde_json::to_value(InstanceDto::from(vanilla)).unwrap();
        assert_eq!(json["loader"], "vanilla");
        assert!(json["loader_version"].is_null());
    }

    #[test]
    fn reads_the_loader_the_interface_asks_for() {
        let request: NewInstanceDto = serde_json::from_value(serde_json::json!({
            "name": "Mods", "version": "1.20.1", "loader": "fabric", "memory_mb": null
        }))
        .unwrap();

        assert_eq!(request.loader, instance::LoaderChoiceDto::Fabric);
    }

    #[test]
    fn reads_auto_as_the_wish_for_mods() {
        let request: NewInstanceDto = serde_json::from_value(serde_json::json!({
            "name": "Mods", "version": "1.20.1", "loader": "auto", "memory_mb": null
        }))
        .unwrap();

        assert_eq!(
            launcher_domain::loader::LoaderWish::from(request.loader),
            launcher_domain::loader::LoaderWish::Mods
        );
    }

    #[test]
    fn reads_the_settings_the_interface_sends() {
        let settings: InstanceSettingsDto = serde_json::from_value(serde_json::json!({
            "memory_mb": 4096,
            "jvm_arguments": ["-XX:+UseG1GC", "-Dname=a b"],
            "display": { "mode": "window", "width": 1280, "height": 720 }
        }))
        .unwrap();
        let domain = launcher_domain::instance::InstanceSettings::try_from(settings).unwrap();

        assert_eq!(domain.memory.maximum_mb(), 4096);
        assert_eq!(
            domain.jvm_arguments.as_slice(),
            ["-XX:+UseG1GC", "-Dname=a b"]
        );
        assert_eq!(
            domain.display,
            launcher_domain::launch::DisplayMode::Window(
                launcher_domain::launch::Resolution::new(1280, 720).unwrap()
            )
        );
        for display in [
            serde_json::json!({ "mode": "game_default" }),
            serde_json::json!({ "mode": "fullscreen" }),
        ] {
            let parsed: DisplayDto = serde_json::from_value(display).unwrap();
            assert!(launcher_domain::launch::DisplayMode::try_from(parsed).is_ok());
        }
    }

    #[test]
    fn refuses_invalid_settings_with_a_translatable_error() {
        let invalid =
            |memory_mb: u32, arguments: &[&str], display: DisplayDto| InstanceSettingsDto {
                memory_mb,
                jvm_arguments: arguments.iter().map(|text| (*text).to_owned()).collect(),
                display,
            };
        let refused = |settings: InstanceSettingsDto| {
            launcher_domain::instance::InstanceSettings::try_from(settings)
                .unwrap_err()
                .code
        };

        assert_eq!(
            refused(invalid(100, &[], DisplayDto::GameDefault)),
            "instance.invalid_memory"
        );
        assert_eq!(
            refused(invalid(2048, &["-Xmx4G"], DisplayDto::GameDefault)),
            "instance.jvm_argument_memory"
        );
        assert_eq!(
            refused(invalid(
                2048,
                &[],
                DisplayDto::Window {
                    width: 10,
                    height: 720
                }
            )),
            "instance.invalid_resolution"
        );
    }

    #[test]
    fn the_launcher_settings_use_the_documented_names() {
        let settings: SettingsDto = serde_json::from_value(serde_json::json!({
            "language": "en", "on_game_start": "keep_open"
        }))
        .unwrap();

        assert_eq!(
            serde_json::to_value(settings).unwrap(),
            serde_json::json!({ "language": "en", "on_game_start": "keep_open" })
        );
        let folder: InstanceFolderDto = serde_json::from_value(serde_json::json!("logs")).unwrap();
        assert_eq!(folder, InstanceFolderDto::Logs);
    }

    #[test]
    fn kinds_round_trip_between_domain_and_dto() {
        for kind in [
            VersionKind::Release,
            VersionKind::Snapshot,
            VersionKind::OldBeta,
            VersionKind::OldAlpha,
        ] {
            assert_eq!(VersionKind::from(VersionKindDto::from(kind)), kind);
        }
    }
}
