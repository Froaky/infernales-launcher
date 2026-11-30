//! Data transfer objects: the shapes the UI sees. TypeScript types are generated from them.

// The contract is published before the commands that emit these events are wired, so some
// shapes are only used by the generated TypeScript for now. The allows go away with them.
mod account;
#[allow(dead_code)]
mod events;
#[allow(dead_code)]
mod instance;

pub use account::AccountDto;
#[allow(unused_imports)]
pub use events::{
    EventName, GameLogEvent, GameStateDto, GameStateEvent, LogLineDto, LogStreamDto,
    OperationFinishedEvent, OperationId, OperationOutcomeDto, OperationProgressEvent, StageDto,
};
#[allow(unused_imports)]
pub use instance::{InstanceDto, InstanceEntryDto, InstanceLimitsDto, LoaderDto, NewInstanceDto};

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
                loader: LoaderDto::Vanilla,
                memory_mb: 2048,
                created_at: 1,
                last_played: None,
            },
        };

        let json = serde_json::to_value(&entry).unwrap();

        assert_eq!(json["status"], "ok");
        assert_eq!(json["instance"]["loader"], "vanilla");
        assert!(json["instance"]["last_played"].is_null());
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
