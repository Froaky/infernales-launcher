import type { ModPlanDto, ModPlanEntryDto, ModSkippedDto } from '../../lib/api';

/** What the "to install" tray says about a plan, in numbers. */
export interface PlanSummary {
  /** Mods that would be downloaded and put in place (new or replacing an older version). */
  readonly changes: number;
  /** How many of those are there because another mod needs them. */
  readonly dependencies: number;
  /** Mods already installed with the version the plan would install. */
  readonly alreadyInstalled: number;
  /** Bytes the plan downloads. */
  readonly bytes: number;
  /** Whether confirming would do anything. */
  readonly hasChanges: boolean;
}

/** Whether `entry` is downloaded when the plan is confirmed. */
export function isChange(entry: ModPlanEntryDto): boolean {
  return entry.action.kind !== 'keep';
}

/** The numbers of a plan. */
export function summarizePlan(plan: ModPlanDto): PlanSummary {
  const changes = plan.entries.filter(isChange);
  return {
    changes: changes.length,
    dependencies: changes.filter((entry) => entry.reason === 'dependency').length,
    alreadyInstalled: plan.entries.length - changes.length,
    bytes: plan.download_bytes,
    hasChanges: changes.length > 0,
  };
}

/** The mods of the plan that are downloaded, in the order the core gave them. */
export function changesOf(plan: ModPlanDto): ModPlanEntryDto[] {
  return plan.entries.filter(isChange);
}

/** The mods of the plan that are there already with the same version. */
export function unchangedOf(plan: ModPlanDto): ModPlanEntryDto[] {
  return plan.entries.filter((entry) => !isChange(entry));
}

/**
 * Whether an update found nothing to do: every mod already has its newest version and nothing
 * was left out.
 */
export function isUpToDate(plan: ModPlanDto): boolean {
  return !plan.entries.some(isChange) && plan.skipped.length === 0;
}

/** The translation key and placeholders that explain why a mod was left out of a plan. */
export function skipMessage(skipped: ModSkippedDto): { key: string; params: Record<string, string> } {
  const mod = skipped.title ?? skipped.project_id;
  switch (skipped.reason.kind) {
    case 'missing_dependency':
      return { key: 'mods.skip.missing_dependency', params: { mod, dependency: skipped.reason.dependency } };
    case 'conflict':
      return { key: 'mods.skip.conflict', params: { mod, with: skipped.reason.with } };
    default:
      return { key: `mods.skip.${skipped.reason.kind}`, params: { mod } };
  }
}
