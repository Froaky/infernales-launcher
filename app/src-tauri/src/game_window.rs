//! What the launcher does with its window when a game opens and when it closes, following the
//! `on_game_start` setting.
//!
//! - `keep_open`: nothing.
//! - `minimize`: the window is minimized when the game opens and brought back when the last
//!   game closes.
//! - `close`: the window is closed when the game opens, which frees the `WebView2`, the part of
//!   the launcher that uses the most memory. The game keeps running and the launcher exits when
//!   the last game does (see `on_event` in `main.rs`). If another instance is still installing
//!   or repairing, the window stays open: closing it would cancel that work.
//!
//! The decisions are pure functions; only [`game_started`] and [`game_exited`] touch windows.

use launcher_domain::settings::OnGameStart;
use tauri::{AppHandle, Manager};

/// What to do with the windows when a game opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OnStart {
    Nothing,
    Minimize,
    Close,
}

/// What to do with the windows when a game closes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OnExit {
    Nothing,
    Restore,
}

fn decide_on_start(choice: OnGameStart, has_other_operations: bool) -> OnStart {
    match choice {
        OnGameStart::KeepOpen => OnStart::Nothing,
        OnGameStart::Minimize => OnStart::Minimize,
        // Closing the window cancels the operations that are running.
        OnGameStart::Close if has_other_operations => OnStart::Nothing,
        OnGameStart::Close => OnStart::Close,
    }
}

fn decide_on_exit(choice: OnGameStart, has_other_games: bool) -> OnExit {
    match choice {
        OnGameStart::Minimize if !has_other_games => OnExit::Restore,
        OnGameStart::Minimize | OnGameStart::KeepOpen | OnGameStart::Close => OnExit::Nothing,
    }
}

/// Applies the choice when a game has just opened.
pub fn game_started(app: &AppHandle, choice: OnGameStart, has_other_operations: bool) {
    let windows = app.webview_windows();
    match decide_on_start(choice, has_other_operations) {
        OnStart::Nothing => {}
        OnStart::Minimize => windows.values().for_each(|window| {
            let _ = window.minimize();
        }),
        OnStart::Close => windows.values().for_each(|window| {
            let _ = window.close();
        }),
    }
}

/// Applies the choice when a game has just closed.
pub fn game_exited(app: &AppHandle, choice: OnGameStart, has_other_games: bool) {
    if decide_on_exit(choice, has_other_games) == OnExit::Nothing {
        return;
    }
    for window in app.webview_windows().values() {
        // A window the player already restored is left alone: no focus is taken from them.
        if window.is_minimized().unwrap_or(false) {
            let _ = window.unminimize();
            let _ = window.set_focus();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeping_the_window_open_does_nothing() {
        for busy in [false, true] {
            assert_eq!(
                decide_on_start(OnGameStart::KeepOpen, busy),
                OnStart::Nothing
            );
        }
        assert_eq!(
            decide_on_exit(OnGameStart::KeepOpen, false),
            OnExit::Nothing
        );
    }

    #[test]
    fn minimizing_happens_at_the_start_and_the_window_returns_with_the_last_game() {
        assert_eq!(
            decide_on_start(OnGameStart::Minimize, true),
            OnStart::Minimize
        );
        assert_eq!(
            decide_on_exit(OnGameStart::Minimize, false),
            OnExit::Restore
        );
        assert_eq!(decide_on_exit(OnGameStart::Minimize, true), OnExit::Nothing);
    }

    #[test]
    fn closing_waits_for_the_other_operations_because_it_would_cancel_them() {
        assert_eq!(decide_on_start(OnGameStart::Close, false), OnStart::Close);
        assert_eq!(decide_on_start(OnGameStart::Close, true), OnStart::Nothing);
        // There is no window to restore: the launcher exits with the last game.
        assert_eq!(decide_on_exit(OnGameStart::Close, false), OnExit::Nothing);
    }
}
