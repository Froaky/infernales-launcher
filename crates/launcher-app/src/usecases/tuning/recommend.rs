//! Use case: the recommended configuration for one instance.

use launcher_domain::hardware::HardwareProfile;
use launcher_domain::instance::InstanceId;
use launcher_domain::tuning::{CurrentSettings, TuningPlan, build_plan};

use super::{DetectHardware, TuningError};
use crate::ports::{
    GameOptionsStore, HardwareCorrectionStore, HardwareProbe, InstanceRepository, SystemMemory,
    TuningBackup, TuningBackups,
};

/// The ports every tuning use case that looks at an instance needs.
pub struct TuningPorts<R, O, B, P, M, C> {
    /// Where instances are kept.
    pub instances: R,
    /// The `options.txt` of each instance.
    pub options: O,
    /// The dated copies taken before a change.
    pub backups: B,
    /// The computer, with the player's corrections.
    pub hardware: DetectHardware<P, M, C>,
}

/// The recommended configuration of one instance on this computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TuningReport {
    /// The computer the plan is for: detected parts with the corrections of the player.
    pub hardware: HardwareProfile,
    /// The class of the computer, and one row per setting.
    pub plan: TuningPlan,
    /// The copy "undo" would go back to, if there is one.
    pub last_backup: Option<TuningBackup>,
}

/// Builds the plan for an instance. Changes nothing.
pub struct RecommendTuning<R, O, B, P, M, C> {
    ports: TuningPorts<R, O, B, P, M, C>,
}

impl<R, O, B, P, M, C> RecommendTuning<R, O, B, P, M, C>
where
    R: InstanceRepository,
    O: GameOptionsStore,
    B: TuningBackups,
    P: HardwareProbe,
    M: SystemMemory,
    C: HardwareCorrectionStore,
{
    /// The use case over `ports`.
    #[must_use]
    pub fn new(ports: TuningPorts<R, O, B, P, M, C>) -> Self {
        Self { ports }
    }

    /// The recommendation for the instance `id`, with the current value of every row.
    ///
    /// # Errors
    /// Returns the reason the instance, its `options.txt` or its copies cannot be read.
    pub fn execute(&self, id: &InstanceId) -> Result<TuningReport, TuningError> {
        report_for(&self.ports, id)
    }
}

/// The plan of `id`, shared by the use cases that need to know what would be recommended.
pub(super) fn report_for<R, O, B, P, M, C>(
    ports: &TuningPorts<R, O, B, P, M, C>,
    id: &InstanceId,
) -> Result<TuningReport, TuningError>
where
    R: InstanceRepository,
    O: GameOptionsStore,
    B: TuningBackups,
    P: HardwareProbe,
    M: SystemMemory,
    C: HardwareCorrectionStore,
{
    let instance = ports.instances.get(id)?;
    let options = ports.options.read(id)?.unwrap_or_default();
    let hardware = ports.hardware.execute().effective;
    let plan = build_plan(
        &hardware,
        &CurrentSettings {
            memory: instance.memory,
            jvm_arguments: &instance.jvm_arguments,
            options: &options,
            loader: instance.loader.kind(),
        },
    );
    Ok(TuningReport {
        hardware,
        plan,
        last_backup: ports.backups.latest(id)?,
    })
}
