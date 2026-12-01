/**
 * The simulated mods commands: the smallest answers that follow the contract. The screens of
 * mods bring their own sample data here when they are built. Development only.
 */
import type { Commands } from '../contract';
import { uiError as error } from './mock-rules';

type ModsCommand =
  | 'search_mods'
  | 'get_mod'
  | 'get_mod_icon'
  | 'list_recipes'
  | 'plan_mod_install'
  | 'plan_mod_updates'
  | 'list_instance_mods'
  | 'plan_mod_removal'
  | 'remove_mods';

type ModsHandlers = {
  [C in ModsCommand]: (args: Commands[C]['args']) => Commands[C]['result'];
};

const EMPTY_PLAN = { entries: [], skipped: [], download_bytes: 0, has_downloads: false };

/** The commands of mods that answer at once; installing and updating are operations. */
export const MOCK_MODS_HANDLERS: ModsHandlers = {
  search_mods: ({ query }) => ({ hits: [], total: 0, offset: query.offset, installed: [] }),
  get_mod: ({ project_id }) => {
    throw error('mods.unknown_project', { project: project_id });
  },
  get_mod_icon: () => {
    throw error('mods.no_icon');
  },
  list_recipes: () => [],
  plan_mod_install: () => EMPTY_PLAN,
  plan_mod_updates: () => EMPTY_PLAN,
  list_instance_mods: () => ({ installed: [], external: [] }),
  plan_mod_removal: () => ({ requested: [], blocked: [], orphans: [], is_allowed: false }),
  remove_mods: () => {
    throw error('mods.nothing_to_remove');
  },
};
