//! Running install and play operations in the background, and following the game.
//!
//! A command reserves the instance and returns the operation id at once; the work runs in a
//! task that reports through events. The reservation (an activity lease) is released before
//! the final event of each step, so the window can start something new as soon as it hears
//! about the end.

use std::sync::Arc;
use std::time::Duration;

use launcher_app::activity::OperationLease;
use launcher_app::game_log::LogBatcher;
use launcher_app::ports::{Clock, GameEvent, GameProcess};
use launcher_app::progress::ThrottledProgress;
use launcher_app::usecases::{
    GetSettings, InstallJob, ModRequest, ModsError, PlayError, RunningGame,
};
use launcher_domain::instance::InstanceId;
use launcher_domain::settings::OnGameStart;
use launcher_infra::time::SystemClock;
use tauri::{AppHandle, Manager};

use crate::dto::{
    EventName, GameLogEvent, GameStateDto, GameStateEvent, LogLineDto, ModInstallReportDto,
    OperationFinishedEvent, OperationId, OperationOutcomeDto,
};
use crate::error::UiError;
use crate::events::{UiProgress, emit};
use crate::game_window;
use crate::state::{AppState, GameControl, RealPlay};

/// What a background operation works on.
pub struct Operation {
    /// The window and the managed state.
    pub app: AppHandle,
    /// The use case.
    pub play: Arc<RealPlay>,
    /// The reservation of the instance.
    pub lease: OperationLease,
    /// The instance.
    pub instance: InstanceId,
}

impl Operation {
    fn id(&self) -> OperationId {
        OperationId(self.lease.id().to_string())
    }

    fn progress(&self) -> ThrottledProgress<UiProgress, SystemClock> {
        let sink = UiProgress::new(self.app.clone(), self.id(), self.instance.to_string());
        ThrottledProgress::new(sink, SystemClock::new())
    }
}

/// Installs everything the instance needs, then reports the outcome.
pub async fn run_install(operation: Operation) {
    let progress = operation.progress();
    let result = operation
        .play
        .install(
            &operation.instance,
            &progress,
            operation.lease.cancellation(),
        )
        .await;
    complete(operation, result);
}

/// Checks every file of the instance, downloads again what is damaged, then reports the
/// outcome.
pub async fn run_repair(operation: Operation) {
    let progress = operation.progress();
    let result = operation
        .play
        .repair(
            &operation.instance,
            &progress,
            operation.lease.cancellation(),
        )
        .await;
    complete(operation, result);
}

/// Frees the instance, then tells the window how the operation ended.
fn complete(operation: Operation, result: Result<(), PlayError>) {
    let Operation {
        app,
        lease,
        instance,
        ..
    } = operation;
    let id = OperationId(lease.id().to_string());
    drop(lease);
    finish(&app, id, &instance, result.err());
}

/// Installs what is missing and starts the game; once it runs, follows it until it exits.
pub async fn run_play(operation: Operation) {
    let progress = operation.progress();
    let result = operation
        .play
        .play(
            &operation.instance,
            &progress,
            operation.lease.cancellation(),
        )
        .await;
    let Operation {
        app,
        lease,
        instance,
        ..
    } = operation;
    let id = OperationId(lease.id().to_string());
    match result {
        Ok(game) => {
            let running = Running {
                app,
                instance,
                lease,
                operation: id,
            };
            running.follow_until_exit(game).await;
        }
        Err(error) => {
            drop(lease);
            finish(&app, id, &instance, Some(error));
        }
    }
}

/// A game that has just opened: the window, the instance and its reservation.
struct Running {
    app: AppHandle,
    instance: InstanceId,
    lease: OperationLease,
    operation: OperationId,
}

impl Running {
    /// Announces the running game, follows it until it exits, then frees the instance and
    /// announces the exit. What happens to the window is the player's choice.
    async fn follow_until_exit<P: GameProcess>(self, game: RunningGame<P>) {
        let Self {
            app,
            instance,
            lease,
            operation,
        } = self;
        lease.mark_game_running();
        let control = GameControl::default();
        let state = app.state::<AppState>();
        state
            .games
            .started(&instance, control.clone(), game.log().clone());
        send_state(&app, &instance, GameStateDto::Running, None);
        finish(&app, operation, &instance, None);
        let choice = on_game_start(&app);
        game_window::game_started(&app, choice, state.activity.has_running_operations());
        let exit_code = follow(&app, &instance, game, &control).await;
        state.games.exited(&instance);
        drop(lease);
        send_state(&app, &instance, GameStateDto::Exited, exit_code);
        game_window::game_exited(&app, choice, state.activity.has_running_games());
        exit_if_nothing_is_left(&app);
    }
}

/// What the player chose to do with the window when a game opens.
fn on_game_start(app: &AppHandle) -> OnGameStart {
    let state = app.state::<AppState>();
    GetSettings::new(&state.settings, &state.locale)
        .execute()
        .on_game_start
}

fn finish(
    app: &AppHandle,
    operation: OperationId,
    instance: &InstanceId,
    error: Option<PlayError>,
) {
    let (outcome, error) = match error {
        None => (OperationOutcomeDto::Completed, None),
        Some(PlayError::Cancelled) => (OperationOutcomeDto::Cancelled, None),
        Some(error) => (OperationOutcomeDto::Failed, Some(UiError::from(error))),
    };
    send_finished(app, operation, instance, (outcome, error, None));
}

/// The last event of an operation: how it ended, its error and, for mods, what it did.
fn send_finished(
    app: &AppHandle,
    operation: OperationId,
    instance: &InstanceId,
    ending: (
        OperationOutcomeDto,
        Option<UiError>,
        Option<ModInstallReportDto>,
    ),
) {
    let (outcome, error, mods) = ending;
    let event = OperationFinishedEvent {
        operation_id: operation,
        instance_id: instance.to_string(),
        outcome,
        error,
        mods,
    };
    emit(app, EventName::OperationFinished, event);
}

/// What a background install or update of mods works on.
pub struct ModsOperation {
    /// The window and the managed state.
    pub app: AppHandle,
    /// The reservation of the instance.
    pub lease: OperationLease,
    /// The instance.
    pub instance: InstanceId,
    /// What to install: projects, a recipe or updates. Only identifiers.
    pub request: ModRequest,
}

/// Installs or updates mods, then reports the outcome and what was done.
pub async fn run_mods(operation: ModsOperation) {
    let ModsOperation {
        app,
        lease,
        instance,
        request,
    } = operation;
    let id = OperationId(lease.id().to_string());
    let sink = ThrottledProgress::new(
        UiProgress::new(app.clone(), id.clone(), instance.to_string()),
        SystemClock::new(),
    );
    let result = {
        let state = app.state::<AppState>();
        let installer = state.mods_installer();
        let job = InstallJob {
            instance: &instance,
            request: &request,
            progress: &sink,
            cancel: lease.cancellation(),
        };
        installer.execute(&job).await
    };
    drop(lease);
    let ending = match result {
        Ok(report) => (
            OperationOutcomeDto::Completed,
            None,
            Some(ModInstallReportDto::from(&report)),
        ),
        Err(ModsError::Cancelled) => (OperationOutcomeDto::Cancelled, None, None),
        Err(error) => (
            OperationOutcomeDto::Failed,
            Some(UiError::from(error)),
            None,
        ),
    };
    send_finished(&app, id, &instance, ending);
}

fn send_state(app: &AppHandle, instance: &InstanceId, state: GameStateDto, exit_code: Option<i32>) {
    let event = GameStateEvent {
        instance_id: instance.to_string(),
        state,
        exit_code,
    };
    emit(app, EventName::GameState, event);
}

/// When nothing waits for a long time: a deadline that never comes first.
const NO_DEADLINE: Duration = Duration::from_secs(3600);

/// Sends the output of the game in batches until it exits, ending it when asked. Returns its
/// exit code, if the system gave one.
async fn follow<P: GameProcess>(
    app: &AppHandle,
    instance: &InstanceId,
    mut game: RunningGame<P>,
    control: &GameControl,
) -> Option<i32> {
    let clock = SystemClock::new();
    let mut batch = LogBatcher::new();
    loop {
        let wait = batch
            .deadline()
            .map_or(NO_DEADLINE, |due| due.saturating_sub(clock.elapsed()));
        tokio::select! {
            event = game.next_event() => match event {
                Ok(GameEvent::Output(line)) => {
                    batch.push(line, clock.elapsed());
                    if batch.is_due(clock.elapsed()) {
                        send_lines(app, instance, &mut batch);
                    }
                }
                Ok(GameEvent::Exited(status)) => {
                    send_lines(app, instance, &mut batch);
                    return status.code;
                }
                // The output can no longer be read: end the game rather than leave it unseen.
                Err(_) => {
                    send_lines(app, instance, &mut batch);
                    let _ = game.kill().await;
                    return None;
                }
            },
            () = control.stop.notified() => {
                let _ = game.kill().await;
            }
            () = tokio::time::sleep(wait) => send_lines(app, instance, &mut batch),
        }
    }
}

fn send_lines(app: &AppHandle, instance: &InstanceId, batch: &mut LogBatcher) {
    let lines: Vec<LogLineDto> = batch.take().into_iter().map(LogLineDto::from).collect();
    if lines.is_empty() {
        return;
    }
    let event = GameLogEvent {
        instance_id: instance.to_string(),
        lines,
    };
    emit(app, EventName::GameLog, event);
}

/// With the window closed, the process only waited for the games: it ends with the last one.
fn exit_if_nothing_is_left(app: &AppHandle) {
    let is_windowless = app.webview_windows().is_empty();
    if is_windowless && !app.state::<AppState>().activity.has_running_games() {
        app.exit(0);
    }
}
