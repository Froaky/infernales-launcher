//! Events the core emits to the UI, and their payloads.
//!
//! Every name is a variant of [`EventName`], so the TypeScript side can only listen to names
//! that exist here.

use launcher_app::ports::{OutputLine, OutputStream};
use serde::Serialize;
use ts_rs::TS;

use super::ModInstallReportDto;
use crate::error::UiError;

/// Identifier of a long operation (install or play), created by the core.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct OperationId(pub String);

/// The names of every event the core emits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub enum EventName {
    /// Payload: [`OperationProgressEvent`].
    #[serde(rename = "infernales://operation-progress")]
    OperationProgress,
    /// Payload: [`OperationFinishedEvent`].
    #[serde(rename = "infernales://operation-finished")]
    OperationFinished,
    /// Payload: [`GameStateEvent`].
    #[serde(rename = "infernales://game-state")]
    GameState,
    /// Payload: [`GameLogEvent`].
    #[serde(rename = "infernales://game-log")]
    GameLog,
}

impl EventName {
    /// The name as Tauri emits it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::OperationProgress => "infernales://operation-progress",
            Self::OperationFinished => "infernales://operation-finished",
            Self::GameState => "infernales://game-state",
            Self::GameLog => "infernales://game-log",
        }
    }
}

/// What a long operation is doing right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub enum StageDto {
    /// Downloading the files of the Minecraft version.
    DownloadingVersion,
    /// Downloading the Java runtime the version needs.
    DownloadingJava,
    /// Unpacking the native libraries.
    ExtractingNatives,
    /// Starting the game process.
    Starting,
    /// Asking the mod source for the versions and dependencies of an install.
    ResolvingMods,
    /// Downloading and verifying mods.
    DownloadingMods,
}

/// How far an operation has gone. At most about ten per second, plus one per stage change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct OperationProgressEvent {
    /// The operation.
    pub operation_id: OperationId,
    /// The instance it works on.
    pub instance_id: String,
    /// Current stage.
    pub stage: StageDto,
    /// Files completed in this stage.
    pub files_done: u32,
    /// Files to download in this stage.
    pub files_total: u32,
    /// Bytes received in this stage.
    #[ts(type = "number")]
    pub bytes_done: u64,
    /// Bytes to download in this stage (files with a published size only).
    #[ts(type = "number")]
    pub bytes_total: u64,
    /// The file being worked on, relative to the data folder, if any.
    pub current: Option<String>,
}

/// How an operation ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub enum OperationOutcomeDto {
    /// Install: every file is in place. Play: the game process started.
    Completed,
    /// Stopped by `cancel_operation` or by closing the window.
    Cancelled,
    /// Stopped by an error, which travels in `error`.
    Failed,
}

/// The last event of an operation. Its id is free again after this.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct OperationFinishedEvent {
    /// The operation.
    pub operation_id: OperationId,
    /// The instance it worked on.
    pub instance_id: String,
    /// How it ended.
    pub outcome: OperationOutcomeDto,
    /// The error when `outcome` is `failed`; `null` otherwise.
    pub error: Option<UiError>,
    /// What a mod install or update did, when `outcome` is `completed`; `null` for every
    /// other operation.
    pub mods: Option<ModInstallReportDto>,
}

/// The life of a game process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub enum GameStateDto {
    /// The game process is being created.
    Starting,
    /// The game process exists. The play operation finishes `completed` right after this.
    Running,
    /// The process ended; `exit_code` says how.
    Exited,
}

/// A change in the state of a game.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct GameStateEvent {
    /// The instance the game belongs to.
    pub instance_id: String,
    /// New state.
    pub state: GameStateDto,
    /// Exit code when `state` is `exited` and the system reported one; `null` otherwise.
    pub exit_code: Option<i32>,
}

/// Which output a log line came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub enum LogStreamDto {
    /// Standard output.
    Stdout,
    /// Standard error.
    Stderr,
}

/// One line the game wrote.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct LogLineDto {
    /// Where it was written.
    pub stream: LogStreamDto,
    /// The text, without its line ending (cut at 16 KB).
    pub text: String,
}

/// A batch of game output: every 100 ms or 200 lines, whichever comes first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../ui/src/lib/api/generated/")]
pub struct GameLogEvent {
    /// The instance the game belongs to.
    pub instance_id: String,
    /// New lines, oldest first.
    pub lines: Vec<LogLineDto>,
}

impl From<OutputLine> for LogLineDto {
    fn from(line: OutputLine) -> Self {
        Self {
            stream: match line.stream {
                OutputStream::Stdout => LogStreamDto::Stdout,
                OutputStream::Stderr => LogStreamDto::Stderr,
            },
            text: line.text,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_names_serialise_as_the_names_tauri_emits() {
        for name in [
            EventName::OperationProgress,
            EventName::OperationFinished,
            EventName::GameState,
            EventName::GameLog,
        ] {
            let serialised = serde_json::to_string(&name).unwrap();
            assert_eq!(serialised, format!("\"{}\"", name.as_str()));
        }
    }

    #[test]
    fn a_failed_operation_carries_its_error() {
        let event = OperationFinishedEvent {
            operation_id: OperationId("op-1".to_owned()),
            instance_id: "0123456789abcdef".to_owned(),
            outcome: OperationOutcomeDto::Failed,
            error: Some(UiError::plain("download.interrupted")),
            mods: None,
        };

        let json = serde_json::to_value(&event).unwrap();

        assert_eq!(json["operation_id"], "op-1");
        assert_eq!(json["outcome"], "failed");
        assert_eq!(json["error"]["code"], "download.interrupted");
    }
}
