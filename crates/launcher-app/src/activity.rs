//! What each instance is doing: at most one operation, maintenance or game at a time.
//!
//! Starting something returns a lease; dropping the lease frees the instance, even when the
//! work ends with an error or a panic. Operations get an [`OperationId`] and a
//! [`CancellationToken`], so they can be cancelled by id.

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use launcher_domain::instance::InstanceId;

use crate::cancellation::CancellationToken;

/// Identifier of a long operation, unique while the program runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OperationId(u64);

impl OperationId {
    /// The number behind the identifier.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }

    /// The identifier with number `value`, as read back from [`OperationId::value`].
    #[must_use]
    pub const fn from_value(value: u64) -> Self {
        Self(value)
    }
}

impl fmt::Display for OperationId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "op-{}", self.0)
    }
}

#[derive(Debug)]
enum Slot {
    Operation {
        id: OperationId,
        cancel: CancellationToken,
    },
    Maintenance,
    Game,
}

#[derive(Debug, Default)]
struct State {
    last_operation: u64,
    slots: HashMap<InstanceId, Slot>,
}

/// The activity of every instance, shared by clones.
#[derive(Debug, Clone, Default)]
pub struct InstanceActivity(Arc<Mutex<State>>);

impl InstanceActivity {
    /// No instance is busy.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Reserves `instance` for a new operation.
    ///
    /// # Errors
    /// Returns [`Busy`] when the instance already has an operation, maintenance or game.
    pub fn start_operation(&self, instance: &InstanceId) -> Result<OperationLease, Busy> {
        let mut state = self.lock();
        ensure_free(&state, instance)?;
        state.last_operation += 1;
        let id = OperationId(state.last_operation);
        let cancel = CancellationToken::new();
        let slot = Slot::Operation {
            id,
            cancel: cancel.clone(),
        };
        state.slots.insert(instance.clone(), slot);
        Ok(OperationLease {
            release: Release::new(self, instance),
            id,
            cancel,
        })
    }

    /// Reserves `instance` for a short change, such as deleting it.
    ///
    /// # Errors
    /// Returns [`Busy`] when the instance already has an operation, maintenance or game.
    pub fn start_maintenance(&self, instance: &InstanceId) -> Result<MaintenanceLease, Busy> {
        let mut state = self.lock();
        ensure_free(&state, instance)?;
        state.slots.insert(instance.clone(), Slot::Maintenance);
        Ok(MaintenanceLease {
            _release: Release::new(self, instance),
        })
    }

    /// Asks the operation `id` to stop.
    ///
    /// # Errors
    /// Returns [`UnknownOperation`] when no running operation has that identifier (it
    /// finished, or its game already started).
    pub fn cancel(&self, id: OperationId) -> Result<(), UnknownOperation> {
        let state = self.lock();
        let cancel = state.slots.values().find_map(|slot| match slot {
            Slot::Operation {
                id: running,
                cancel,
            } if *running == id => Some(cancel),
            _ => None,
        });
        cancel
            .map(CancellationToken::cancel)
            .ok_or(UnknownOperation)
    }

    /// Asks every running operation to stop. Games are not affected.
    pub fn cancel_all_operations(&self) {
        for slot in self.lock().slots.values() {
            if let Slot::Operation { cancel, .. } = slot {
                cancel.cancel();
            }
        }
    }

    /// Whether any instance is installing, repairing or starting its game. A game that is
    /// already running does not count.
    #[must_use]
    pub fn has_running_operations(&self) -> bool {
        self.lock()
            .slots
            .values()
            .any(|slot| matches!(slot, Slot::Operation { .. }))
    }

    /// Whether any instance has a game running.
    #[must_use]
    pub fn has_running_games(&self) -> bool {
        self.lock()
            .slots
            .values()
            .any(|slot| matches!(slot, Slot::Game))
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        // A poisoned lock only means a holder panicked; the map itself is still consistent.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn ensure_free(state: &State, instance: &InstanceId) -> Result<(), Busy> {
    match state.slots.get(instance) {
        None => Ok(()),
        Some(Slot::Game) => Err(Busy::GameRunning),
        Some(_) => Err(Busy::OperationRunning),
    }
}

/// Frees an instance when dropped.
#[derive(Debug)]
struct Release {
    activity: InstanceActivity,
    instance: InstanceId,
}

impl Release {
    fn new(activity: &InstanceActivity, instance: &InstanceId) -> Self {
        Self {
            activity: activity.clone(),
            instance: instance.clone(),
        }
    }
}

impl Drop for Release {
    fn drop(&mut self) {
        self.activity.lock().slots.remove(&self.instance);
    }
}

/// An instance reserved for an operation. Dropping it frees the instance.
#[derive(Debug)]
pub struct OperationLease {
    release: Release,
    id: OperationId,
    cancel: CancellationToken,
}

impl OperationLease {
    /// The identifier of the operation.
    #[must_use]
    pub fn id(&self) -> OperationId {
        self.id
    }

    /// The token the operation must honour.
    #[must_use]
    pub fn cancellation(&self) -> &CancellationToken {
        &self.cancel
    }

    /// The operation started the game: from now on the instance is busy with the game, and
    /// the operation can no longer be cancelled. The instance is freed when the lease drops.
    pub fn mark_game_running(&self) {
        let mut state = self.release.activity.lock();
        state
            .slots
            .insert(self.release.instance.clone(), Slot::Game);
    }
}

/// An instance reserved for a short change. Dropping it frees the instance.
#[derive(Debug)]
pub struct MaintenanceLease {
    _release: Release,
}

/// Why an instance cannot start something new.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Busy {
    /// It is installing, starting the game, or being changed.
    #[error("the instance already has an operation in progress")]
    OperationRunning,
    /// Its game is running.
    #[error("the game of the instance is running")]
    GameRunning,
}

/// No running operation has that identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("no running operation has that identifier")]
pub struct UnknownOperation;

#[cfg(test)]
#[path = "activity_tests.rs"]
mod tests;
