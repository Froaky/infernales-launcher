import { describe, expect, it } from 'vitest';

import type { InstalledModEntryDto, ModPlanDto, ModPlanEntryDto } from '../../lib/api';
import { changesOf, isUpToDate, skipMessage, summarizePlan, unchangedOf } from './plan-summary';
import { dependentTitles, distinctDependents, idsWithDependents } from './removal';
import { isPicked, isSameSource, pickedProjects, toSelection, withoutProject, withProject, type TraySource } from './tray-source';

function entry(slug: string, action: ModPlanEntryDto['action'], reason: ModPlanEntryDto['reason'] = 'chosen'): ModPlanEntryDto {
  return {
    project: {
      id: `id-${slug}`, slug, title: slug, description: '', downloads: 0, categories: [],
      client_side: 'required', server_side: 'optional', has_icon: false,
    },
    version: { id: `v-${slug}`, number: '1.0.0', channel: 'release', size: 100 },
    reason, required_by: [], action,
  };
}

function plan(entries: ModPlanEntryDto[], skipped: ModPlanDto['skipped'] = []): ModPlanDto {
  const bytes = entries.filter((item) => item.action.kind !== 'keep').length * 100;
  return { entries, skipped, download_bytes: bytes, has_downloads: bytes > 0 };
}

describe('summarizePlan', () => {
  it('counts what is downloaded, which of it is a dependency and what is already installed', () => {
    const summary = summarizePlan(
      plan([entry('iris', { kind: 'install' }), entry('sodium', { kind: 'replace', replaces: 'v' }, 'dependency'), entry('lithium', { kind: 'keep' })]),
    );
    expect(summary).toEqual({ changes: 2, dependencies: 1, alreadyInstalled: 1, bytes: 200, hasChanges: true });
  });

  it('has no changes when everything is already installed', () => {
    expect(summarizePlan(plan([entry('lithium', { kind: 'keep' })])).hasChanges).toBe(false);
  });

  it('splits the entries into the ones that change and the ones that stay', () => {
    const all = plan([entry('a', { kind: 'install' }), entry('b', { kind: 'keep' })]);
    expect(changesOf(all).map((item) => item.project.slug)).toEqual(['a']);
    expect(unchangedOf(all).map((item) => item.project.slug)).toEqual(['b']);
  });
});

describe('isUpToDate', () => {
  it('is true when nothing changes and nothing was left out', () => {
    expect(isUpToDate(plan([entry('a', { kind: 'keep' })]))).toBe(true);
    expect(isUpToDate(plan([]))).toBe(true);
  });

  it('is false when something would change or something was left out', () => {
    expect(isUpToDate(plan([entry('a', { kind: 'replace', replaces: 'v' })]))).toBe(false);
    expect(isUpToDate(plan([], [{ project_id: 'x', title: null, reason: { kind: 'not_found' } }]))).toBe(false);
  });
});

describe('skipMessage', () => {
  it('names the mod by its title, or by its id when the title is unknown', () => {
    expect(skipMessage({ project_id: 'x', title: 'New Shiny', reason: { kind: 'no_compatible_version' } })).toEqual({
      key: 'mods.skip.no_compatible_version', params: { mod: 'New Shiny' },
    });
    expect(skipMessage({ project_id: 'x', title: null, reason: { kind: 'not_found' } }).params).toEqual({ mod: 'x' });
  });

  it('carries the other mod of a conflict and of a missing dependency', () => {
    expect(skipMessage({ project_id: 'x', title: 'A', reason: { kind: 'conflict', with: 'B' } }).params).toEqual({ mod: 'A', with: 'B' });
    expect(skipMessage({ project_id: 'x', title: 'A', reason: { kind: 'missing_dependency', dependency: 'C' } }).params).toEqual({ mod: 'A', dependency: 'C' });
  });
});

describe('the sources of the tray', () => {
  const slugsOf = (recipeId: string) => (recipeId === 'shaders' ? ['iris', 'sodium'] : []);

  it('adds a mod to the picked ones once', () => {
    const one = withProject(null, 'a', slugsOf);
    const two = withProject(one, 'b', slugsOf);
    expect(withProject(two, 'a', slugsOf)).toEqual({ kind: 'projects', ids: ['a', 'b'] });
  });

  it('opens a recipe into its mods when another mod is added to it', () => {
    expect(withProject({ kind: 'recipe', recipeId: 'shaders' }, 'jade', slugsOf)).toEqual({ kind: 'projects', ids: ['iris', 'sodium', 'jade'] });
  });

  it('takes a mod out by id or by slug and leaves nothing when it was the last one', () => {
    const picked: TraySource = { kind: 'projects', ids: ['sodium', 'id-iris'] };
    expect(withoutProject(picked, ['id-sodium', 'sodium'], slugsOf)).toEqual({ kind: 'projects', ids: ['id-iris'] });
    expect(withoutProject({ kind: 'projects', ids: ['a'] }, ['a'], slugsOf)).toBeNull();
  });

  it('takes a mod out of a recipe and keeps the rest', () => {
    expect(withoutProject({ kind: 'recipe', recipeId: 'shaders' }, ['sodium'], slugsOf)).toEqual({ kind: 'projects', ids: ['iris'] });
  });

  it('knows whether a mod is picked by any of its names', () => {
    const picked: TraySource = { kind: 'projects', ids: ['sodium'] };
    expect(isPicked(picked, ['id-sodium', 'sodium'])).toBe(true);
    expect(isPicked(picked, ['id-iris', 'iris'])).toBe(false);
    expect(pickedProjects({ kind: 'updates', ids: null })).toEqual([]);
  });

  it('asks the core for projects or for a recipe, and for nothing in the case of an update', () => {
    expect(toSelection({ kind: 'recipe', recipeId: 'shaders' })).toEqual({ kind: 'recipe', recipe_id: 'shaders' });
    expect(toSelection({ kind: 'projects', ids: ['a'] })).toEqual({ kind: 'projects', project_ids: ['a'] });
    expect(toSelection({ kind: 'updates', ids: null })).toBeNull();
  });

  it('compares sources by what they would plan', () => {
    expect(isSameSource({ kind: 'recipe', recipeId: 'a' }, { kind: 'recipe', recipeId: 'a' })).toBe(true);
    expect(isSameSource({ kind: 'recipe', recipeId: 'a' }, { kind: 'recipe', recipeId: 'b' })).toBe(false);
    expect(isSameSource({ kind: 'updates', ids: null }, { kind: 'updates', ids: ['a'] })).toBe(false);
    expect(isSameSource({ kind: 'updates', ids: null }, { kind: 'updates', ids: null })).toBe(true);
    expect(isSameSource(null, null)).toBe(true);
    expect(isSameSource(null, { kind: 'updates', ids: null })).toBe(false);
  });
});

describe('removal', () => {
  const installed: InstalledModEntryDto[] = [
    { installed: { project_id: 'sodium', slug: 'sodium', title: 'Sodium', version_number: '1', file_name: 's.jar', size: 1, reason: 'dependency', requires: [] }, is_present: true },
    { installed: { project_id: 'iris', slug: 'iris', title: 'Iris', version_number: '1', file_name: 'i.jar', size: 1, reason: 'chosen', requires: ['sodium'] }, is_present: true },
  ];

  it('says who needs a mod', () => {
    expect(dependentTitles(installed, 'sodium')).toEqual(['Iris']);
    expect(dependentTitles(installed, 'iris')).toEqual([]);
  });

  it('adds whoever needs the mods to remove, once', () => {
    const blocked = [
      { project: { id: 'sodium', title: 'Sodium' }, dependents: [{ id: 'iris', title: 'Iris' }] },
      { project: { id: 'lithium', title: 'Lithium' }, dependents: [{ id: 'iris', title: 'Iris' }] },
    ];
    expect(idsWithDependents(['sodium', 'lithium'], blocked)).toEqual(['sodium', 'lithium', 'iris']);
    expect(distinctDependents(blocked)).toEqual([{ id: 'iris', title: 'Iris' }]);
  });
});
