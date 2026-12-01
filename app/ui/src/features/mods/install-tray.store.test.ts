import { describe, expect, it, vi } from 'vitest';

import {
  ApiError,
  type ModPlanDto,
  type ModPlanEntryDto,
  type OperationFinishedEvent,
  type OperationProgressEvent,
} from '../../lib/api';
import { InstallTrayStore, type TrayApi } from './install-tray.store.svelte';

const INSTANCE = '5c0ffee5deadbeef';

function entry(slug: string, action: ModPlanEntryDto['action'] = { kind: 'install' }): ModPlanEntryDto {
  return {
    project: { id: `id-${slug}`, slug, title: slug, description: '', downloads: 0, categories: [], client_side: 'required', server_side: 'optional', has_icon: false },
    version: { id: `v-${slug}`, number: '1.0.0', channel: 'release', size: 1000 },
    reason: 'chosen', required_by: [], action,
  };
}

const PLAN: ModPlanDto = { entries: [entry('iris'), entry('sodium')], skipped: [], download_bytes: 2000, has_downloads: true };
const NOTHING_NEW: ModPlanDto = { entries: [entry('sodium', { kind: 'keep' })], skipped: [], download_bytes: 0, has_downloads: false };

function progress(operationId: string, instanceId = INSTANCE): OperationProgressEvent {
  return { operation_id: operationId, instance_id: instanceId, stage: 'downloading_mods', files_done: 1, files_total: 2, bytes_done: 1000, bytes_total: 2000, current: null };
}

function finished(operationId: string, outcome: OperationFinishedEvent['outcome'], extra: Partial<OperationFinishedEvent> = {}): OperationFinishedEvent {
  return { operation_id: operationId, instance_id: INSTANCE, outcome, error: null, mods: null, ...extra };
}

function setup(overrides: Partial<TrayApi> = {}) {
  let sendProgress: (event: OperationProgressEvent) => void = () => {};
  let sendFinished: (event: OperationFinishedEvent) => void = () => {};
  const api: TrayApi = {
    planModInstall: vi.fn(async () => PLAN),
    planModUpdates: vi.fn(async () => PLAN),
    installMods: vi.fn(async () => 'op-1'),
    updateMods: vi.fn(async () => 'op-2'),
    cancelOperation: vi.fn(async () => {}),
    onOperationProgress: async (handler) => { sendProgress = handler; return () => {}; },
    onOperationFinished: async (handler) => { sendFinished = handler; return () => {}; },
    ...overrides,
  };
  const onFinished = vi.fn();
  const store = new InstallTrayStore((recipeId) => (recipeId === 'shaders' ? ['iris', 'sodium'] : []), onFinished, api);
  store.setInstance(INSTANCE);
  return { store, api, onFinished, progress: (event: OperationProgressEvent) => sendProgress(event), finished: (event: OperationFinishedEvent) => sendFinished(event) };
}

describe('InstallTrayStore: nothing is installed without the summary', () => {
  it('plans a recipe and shows the plan without installing anything', async () => {
    const { store, api } = setup();
    await store.chooseRecipe('shaders');
    expect(store.state).toMatchObject({ phase: 'ready', plan: PLAN });
    expect(api.planModInstall).toHaveBeenCalledWith(INSTANCE, { kind: 'recipe', recipe_id: 'shaders' });
    expect(api.installMods).not.toHaveBeenCalled();
  });

  it('does not confirm from an empty tray', async () => {
    const { store, api } = setup();
    await store.confirm();
    expect(api.installMods).not.toHaveBeenCalled();
    expect(store.state.phase).toBe('idle');
  });

  it('does not confirm a plan that changes nothing', async () => {
    const { store, api } = setup({ planModInstall: vi.fn(async () => NOTHING_NEW) });
    await store.addPick('sodium');
    await store.confirm();
    expect(api.installMods).not.toHaveBeenCalled();
    expect(store.state.phase).toBe('ready');
  });

  it('shows the error of a plan that failed and plans again on retry', async () => {
    let fails = true;
    const { store } = setup({
      planModInstall: vi.fn(async () => {
        if (fails) throw new ApiError('mods.source_unreachable');
        return PLAN;
      }),
    });
    await store.chooseRecipe('shaders');
    expect(store.state).toMatchObject({ phase: 'plan-failed', error: { code: 'mods.source_unreachable' } });
    fails = false;
    await store.retryPlan();
    expect(store.state.phase).toBe('ready');
  });

  it('only keeps the answer of the newest plan', async () => {
    const answers = new Map<string, (plan: ModPlanDto) => void>();
    const { store } = setup({
      planModInstall: vi.fn((_instance, selection) => new Promise<ModPlanDto>((resolve) => {
        answers.set(selection.kind === 'recipe' ? selection.recipe_id : 'projects', resolve);
      })),
    });
    const first = store.chooseRecipe('minimap');
    const second = store.chooseRecipe('shaders');
    answers.get('shaders')?.(PLAN);
    await second;
    answers.get('minimap')?.(NOTHING_NEW);
    await first;
    expect(store.state).toMatchObject({ phase: 'ready', source: { kind: 'recipe', recipeId: 'shaders' }, plan: PLAN });
  });
});

describe('InstallTrayStore: picking mods', () => {
  it('plans the mods picked one by one with their ids only', async () => {
    const { store, api } = setup();
    await store.addPick('id-iris');
    await store.addPick('id-jade');
    expect(api.planModInstall).toHaveBeenLastCalledWith(INSTANCE, { kind: 'projects', project_ids: ['id-iris', 'id-jade'] });
    expect(store.isPicked(['id-iris', 'iris'])).toBe(true);
    expect(store.isPicked(['id-sodium'])).toBe(false);
  });

  it('opens a recipe into its mods to take one out and plans the rest', async () => {
    const { store, api } = setup();
    await store.chooseRecipe('shaders');
    await store.removePick(['id-sodium', 'sodium']);
    expect(api.planModInstall).toHaveBeenLastCalledWith(INSTANCE, { kind: 'projects', project_ids: ['iris'] });
  });

  it('empties the tray when the last mod is taken out', async () => {
    const { store } = setup();
    await store.addPick('id-iris');
    await store.removePick(['id-iris']);
    expect(store.state.phase).toBe('idle');
  });

  it('forgets the plan when it points at another instance', async () => {
    const { store } = setup();
    await store.chooseRecipe('shaders');
    store.setInstance('another');
    expect(store.state.phase).toBe('idle');
  });
});

describe('InstallTrayStore: installing', () => {
  it('sends only identifiers, follows the progress and ends with the report', async () => {
    const { store, api, onFinished, ...events } = setup();
    await store.start();
    await store.chooseRecipe('shaders');
    await store.confirm();
    expect(api.installMods).toHaveBeenCalledWith(INSTANCE, { kind: 'recipe', recipe_id: 'shaders' });
    expect(store.isBusy(INSTANCE)).toBe(true);
    events.progress(progress('op-1'));
    expect(store.state).toMatchObject({ phase: 'installing', operationId: 'op-1', progress: { stage: 'downloading_mods' } });
    const report = { mods: [{ project_id: 'id-iris', title: 'Iris', version_number: '1.0.0', was_downloaded: true }], skipped: [], downloaded_bytes: 2000 };
    events.finished(finished('op-1', 'completed', { mods: report }));
    expect(store.state).toEqual({ phase: 'done', report });
    expect(store.isBusy(INSTANCE)).toBe(false);
    expect(onFinished).toHaveBeenCalledWith(INSTANCE, 'completed');
  });

  it('installs the picked mods by id and updates with the ids asked', async () => {
    const { store, api } = setup();
    await store.addPick('id-iris');
    await store.confirm();
    expect(api.installMods).toHaveBeenCalledWith(INSTANCE, { kind: 'projects', project_ids: ['id-iris'] });
    const other = setup();
    await other.store.updateAll();
    await other.store.confirm();
    expect(other.api.updateMods).toHaveBeenCalledWith(INSTANCE, null);
  });

  it('cancels, keeps the plan and lets the player install again', async () => {
    const { store, api, ...events } = setup();
    await store.start();
    await store.chooseRecipe('shaders');
    await store.confirm();
    events.progress(progress('op-1'));
    await store.cancel();
    expect(api.cancelOperation).toHaveBeenCalledWith('op-1');
    expect(store.state).toMatchObject({ phase: 'installing', isCancelling: true });
    events.finished(finished('op-1', 'cancelled'));
    expect(store.state).toMatchObject({ phase: 'cancelled', plan: PLAN });
    await store.confirm();
    expect(store.state.phase).toBe('installing');
  });

  it('shows the error of an installation that failed and can try again', async () => {
    const { store, ...events } = setup();
    await store.start();
    await store.chooseRecipe('shaders');
    await store.confirm();
    events.finished(finished('op-1', 'failed', { error: { code: 'download.interrupted', params: { file: 'a.jar' } } }));
    expect(store.state).toMatchObject({ phase: 'install-failed', error: { code: 'download.interrupted' } });
    await store.confirm();
    expect(store.state.phase).toBe('installing');
  });

  it('shows the error when the core refuses to start it', async () => {
    const { store } = setup({ installMods: vi.fn(async () => { throw new ApiError('game.already_running', { instance_id: INSTANCE }); }) });
    await store.chooseRecipe('shaders');
    await store.confirm();
    expect(store.state).toMatchObject({ phase: 'install-failed', error: { code: 'game.already_running' } });
  });

  it('ignores the events of other instances and of other operations', async () => {
    const { store, ...events } = setup();
    await store.start();
    await store.chooseRecipe('shaders');
    await store.confirm();
    events.progress(progress('op-1'));
    events.progress(progress('op-9', 'another'));
    events.finished({ ...finished('op-1', 'completed'), instance_id: 'another' });
    events.finished(finished('op-7', 'completed'));
    expect(store.state.phase).toBe('installing');
  });

  it('does not change the plan or the instance while installing', async () => {
    const { store, api } = setup();
    await store.chooseRecipe('shaders');
    await store.confirm();
    await store.chooseRecipe('minimap');
    store.setInstance('another');
    store.clear();
    expect(store.state.phase).toBe('installing');
    expect(api.planModInstall).toHaveBeenCalledTimes(1);
  });

  it('says every mod is on its newest version when an update has nothing to do', async () => {
    const { store } = setup({ planModUpdates: vi.fn(async () => NOTHING_NEW) });
    await store.updateAll();
    expect(store.state.phase).toBe('up-to-date');
  });

  it('closes a finished result and leaves the tray empty', async () => {
    const { store, ...events } = setup();
    await store.start();
    await store.chooseRecipe('shaders');
    await store.confirm();
    events.finished(finished('op-1', 'completed'));
    store.dismiss();
    expect(store.state.phase).toBe('idle');
  });
});
