import type { ModSelectionDto } from '../../lib/api';

/**
 * What the "to install" tray was asked to plan: a recipe, mods picked one by one, or the update
 * of what is installed (`null` ids mean all of it).
 */
export type TraySource =
  | { readonly kind: 'recipe'; readonly recipeId: string }
  | { readonly kind: 'projects'; readonly ids: readonly string[] }
  | { readonly kind: 'updates'; readonly ids: readonly string[] | null };

/** The ids a mod is known by, so a pick made by id and one made by slug are the same pick. */
export type ProjectKeys = readonly string[];

/** Whether two sources would plan the same thing. */
export function isSameSource(a: TraySource | null, b: TraySource | null): boolean {
  if (a === null || b === null) return a === b;
  if (a.kind === 'recipe') return b.kind === 'recipe' && a.recipeId === b.recipeId;
  if (a.kind === 'projects') return b.kind === 'projects' && sameIds(a.ids, b.ids);
  return b.kind === 'updates' && (a.ids === null || b.ids === null ? a.ids === b.ids : sameIds(a.ids, b.ids));
}

function sameIds(a: readonly string[], b: readonly string[]): boolean {
  return a.length === b.length && a.every((id, index) => id === b[index]);
}

/** The projects a source names, or an empty list for a recipe and an update. */
export function pickedProjects(source: TraySource | null): readonly string[] {
  return source?.kind === 'projects' ? source.ids : [];
}

/** Whether any of `keys` (id or slug of one mod) is among the picked projects. */
export function isPicked(source: TraySource | null, keys: ProjectKeys): boolean {
  return pickedProjects(source).some((id) => keys.includes(id));
}

/**
 * The source after adding one mod: the picked projects plus it. A recipe is opened up into its
 * mods (by slug, which the core accepts as a name) so a mod can be added to it.
 */
export function withProject(
  source: TraySource | null,
  id: string,
  recipeSlugs: (recipeId: string) => readonly string[],
): TraySource {
  const current = source?.kind === 'recipe' ? recipeSlugs(source.recipeId) : pickedProjects(source);
  return { kind: 'projects', ids: current.includes(id) ? current : [...current, id] };
}

/**
 * The source after taking one mod out. `null` when nothing is left. For a recipe the mod leaves
 * the recipe's list, so the rest can still be installed.
 */
export function withoutProject(
  source: TraySource | null,
  keys: ProjectKeys,
  recipeSlugs: (recipeId: string) => readonly string[],
): TraySource | null {
  const current = source?.kind === 'recipe' ? recipeSlugs(source.recipeId) : pickedProjects(source);
  const rest = current.filter((id) => !keys.includes(id));
  return rest.length === 0 ? null : { kind: 'projects', ids: rest };
}

/** What `install_mods` and `plan_mod_install` take for a source that installs; `null` for updates. */
export function toSelection(source: TraySource): ModSelectionDto | null {
  if (source.kind === 'recipe') return { kind: 'recipe', recipe_id: source.recipeId };
  if (source.kind === 'projects') return { kind: 'projects', project_ids: [...source.ids] };
  return null;
}
