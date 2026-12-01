//! Turning what the core reports into events for the window.

use std::sync::{Mutex, PoisonError};

use launcher_app::ports::{ProgressEvent, ProgressSink, Stage};
use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::dto::{
    EventName, GameStateDto, GameStateEvent, OperationId, OperationProgressEvent, StageDto,
};

/// Sends `payload` as `event` to the window. A window that is gone or a failed send is not
/// an error for the core: the operation goes on and its result is still recorded.
pub fn emit<S: Serialize + Clone>(app: &AppHandle, event: EventName, payload: S) {
    let _ = app.emit(event.as_str(), payload);
}

/// A [`ProgressSink`] that emits `operation-progress` events, tagged with the operation, its
/// instance and the current stage. Wrap it in a `ThrottledProgress` to send about ten per
/// second.
pub struct UiProgress {
    app: AppHandle,
    operation: OperationId,
    instance: String,
    stage: Mutex<StageDto>,
}

impl UiProgress {
    /// Progress of `operation` on `instance`.
    pub fn new(app: AppHandle, operation: OperationId, instance: String) -> Self {
        Self {
            app,
            operation,
            instance,
            stage: Mutex::new(StageDto::DownloadingVersion),
        }
    }

    fn current_stage(&self) -> StageDto {
        *self.stage.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn send(&self, event: OperationProgressEvent) {
        emit(&self.app, EventName::OperationProgress, event);
    }
}

impl ProgressSink for UiProgress {
    fn report(&self, event: &ProgressEvent<'_>) {
        self.send(OperationProgressEvent {
            operation_id: self.operation.clone(),
            instance_id: self.instance.clone(),
            stage: self.current_stage(),
            files_done: saturate(event.files_done),
            files_total: saturate(event.files_total),
            bytes_done: event.bytes_done,
            bytes_total: event.bytes_total,
            current: event.current.map(ToString::to_string),
        });
    }

    fn stage(&self, stage: Stage) {
        let stage = StageDto::from(stage);
        *self.stage.lock().unwrap_or_else(PoisonError::into_inner) = stage;
        self.send(OperationProgressEvent {
            operation_id: self.operation.clone(),
            instance_id: self.instance.clone(),
            stage,
            files_done: 0,
            files_total: 0,
            bytes_done: 0,
            bytes_total: 0,
            current: None,
        });
        if stage == StageDto::Starting {
            emit(
                &self.app,
                EventName::GameState,
                GameStateEvent {
                    instance_id: self.instance.clone(),
                    state: GameStateDto::Starting,
                    exit_code: None,
                },
            );
        }
    }
}

fn saturate(count: usize) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}

impl From<Stage> for StageDto {
    fn from(stage: Stage) -> Self {
        match stage {
            Stage::DownloadingVersion => Self::DownloadingVersion,
            Stage::DownloadingJava => Self::DownloadingJava,
            Stage::ExtractingNatives => Self::ExtractingNatives,
            Stage::Starting => Self::Starting,
            Stage::ResolvingMods => Self::ResolvingMods,
            Stage::DownloadingMods => Self::DownloadingMods,
        }
    }
}
