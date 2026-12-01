import type { InstalledModDto, InstalledModEntryDto, ModBlockerDto, ModRefDto } from '../../lib/api';

/** The installed mods that need `projectId`, so removing it would leave them broken. */
export function dependentsOf(installed: readonly InstalledModEntryDto[], projectId: string): InstalledModDto[] {
  return installed.map((entry) => entry.installed).filter((mod) => mod.requires.includes(projectId));
}

/** The names of the mods that need `projectId`, for "needed by Iris". */
export function dependentTitles(installed: readonly InstalledModEntryDto[], projectId: string): string[] {
  return dependentsOf(installed, projectId).map((mod) => mod.title);
}

/** Every mod that has to go with the requested ones: the requested ids plus whoever needs them. */
export function idsWithDependents(ids: readonly string[], blocked: readonly ModBlockerDto[]): string[] {
  const all = new Set(ids);
  for (const item of blocked) for (const dependent of item.dependents) all.add(dependent.id);
  return [...all];
}

/** The mods that block a removal, without repeats, in the order they were found. */
export function distinctDependents(blocked: readonly ModBlockerDto[]): ModRefDto[] {
  const seen = new Map<string, ModRefDto>();
  for (const item of blocked) for (const dependent of item.dependents) seen.set(dependent.id, dependent);
  return [...seen.values()];
}
