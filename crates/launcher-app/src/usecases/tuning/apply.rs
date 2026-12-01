//! Use case: apply the rows of the recommendation the player ticked.

use launcher_domain::instance::{Instance, InstanceId, InstanceSettings};
use launcher_domain::tuning::{Setting, TuningChanges};

use super::recommend::report_for;
use super::{TuningError, TuningPorts};
use crate::activity::InstanceActivity;
use crate::ports::{
    GameOptionsStore, HardwareCorrectionStore, HardwareProbe, InstanceRepository, SystemMemory,
    TuningBackup, TuningBackups, WallClock,
};

/// What applying did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TuningApplied {
    /// The settings that were written, in the order of the plan. Empty when everything ticked
    /// already had the recommended value (nothing was written and no copy was made).
    pub settings: Vec<Setting>,
    /// The copy taken before writing, which "undo" restores. `None` when nothing was written.
    pub backup: Option<TuningBackup>,
    /// The recipe of mods the player ticked. Nothing was installed: the interface offers it
    /// through the mods flow, which shows the plan and asks for confirmation.
    pub mod_recipe: Option<&'static str>,
}

/// Applies the ticked rows to one instance, after a dated copy of its files.
pub struct ApplyTuning<R, O, B, P, M, C, W> {
    ports: TuningPorts<R, O, B, P, M, C>,
    clock: W,
    activity: InstanceActivity,
}

impl<R, O, B, P, M, C, W> ApplyTuning<R, O, B, P, M, C, W>
where
    R: InstanceRepository,
    O: GameOptionsStore,
    B: TuningBackups,
    P: HardwareProbe,
    M: SystemMemory,
    C: HardwareCorrectionStore,
    W: WallClock,
{
    /// The use case over `ports`, dating copies with `clock` and checking `activity` first.
    #[must_use]
    pub fn new(ports: TuningPorts<R, O, B, P, M, C>, clock: W, activity: InstanceActivity) -> Self {
        Self {
            ports,
            clock,
            activity,
        }
    }

    /// Applies the `chosen` settings to the instance `id`. The recommended values are computed
    /// again here, so the interface only says which rows it ticked. A row that would change
    /// nothing, or cannot be applied to the instance, is skipped.
    ///
    /// If writing fails halfway, the copy is put back and the instance is left as it was.
    ///
    /// # Errors
    /// Returns [`TuningError::Busy`] while the instance installs or plays, or the reason the
    /// instance, its options or the copy cannot be read or written.
    pub fn execute(
        &self,
        id: &InstanceId,
        chosen: &[Setting],
    ) -> Result<TuningApplied, TuningError> {
        let _lease = self.activity.start_maintenance(id)?;
        let report = report_for(&self.ports, id)?;
        let changes = TuningChanges::select(&report.plan, chosen)?;
        if changes.writes_nothing() {
            return Ok(TuningApplied {
                settings: Vec::new(),
                backup: None,
                mod_recipe: changes.mod_recipe,
            });
        }
        let backup = self.ports.backups.create(id, self.clock.now())?;
        if let Err(error) = self.write(id, &changes) {
            // Best effort: the error that matters to the player is the one that stopped the write.
            if self.ports.backups.restore(id, &backup).is_ok() {
                let _ = self.ports.backups.discard(id, &backup);
            }
            return Err(error);
        }
        Ok(TuningApplied {
            settings: changes.settings,
            backup: Some(backup),
            mod_recipe: changes.mod_recipe,
        })
    }

    fn write(&self, id: &InstanceId, changes: &TuningChanges) -> Result<(), TuningError> {
        if !changes.options.is_empty() {
            self.ports.options.update(id, &changes.options)?;
        }
        if changes.changes_the_instance() {
            let instance = self.ports.instances.get(id)?;
            self.ports
                .instances
                .save(&with_changes(instance, changes))?;
        }
        Ok(())
    }
}

fn with_changes(instance: Instance, changes: &TuningChanges) -> Instance {
    let current = instance.settings();
    instance.with_settings(InstanceSettings {
        memory: changes.memory.unwrap_or(current.memory),
        jvm_arguments: changes
            .jvm_arguments
            .clone()
            .unwrap_or(current.jvm_arguments),
        display: current.display,
    })
}
