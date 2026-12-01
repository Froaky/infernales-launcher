import { describe, expect, it, vi } from 'vitest';

import { ApiError, type ModDetailDto, type ModProjectDto, type ModSearchResultsDto } from '../../lib/api';
import { ModSearchStore, type SearchApi } from './mod-search.store.svelte';

const INSTANCE = '5c0ffee5deadbeef';

function project(slug: string): ModProjectDto {
  return { id: `id-${slug}`, slug, title: slug, description: '', downloads: 1, categories: [], client_side: 'required', server_side: 'optional', has_icon: true };
}

function results(total: number, offset = 0): ModSearchResultsDto {
  return { hits: [project('sodium')], total, offset, installed: [] };
}

function setup(overrides: Partial<SearchApi> = {}) {
  const api: SearchApi = {
    searchMods: vi.fn(async (_id, query) => results(45, query.offset)),
    getMod: vi.fn(async (): Promise<ModDetailDto> => ({ project: project('sodium'), version: { id: 'v', number: '1.0', channel: 'release', size: 5 }, installed: null })),
    getModIcon: vi.fn(async (id: string) => `data:image/svg+xml;base64,${id}`),
    planModInstall: vi.fn(async () => ({ entries: [], skipped: [], download_bytes: 0, has_downloads: false })),
    ...overrides,
  };
  const store = new ModSearchStore(api);
  store.setInstance(INSTANCE);
  return { store, api };
}

describe('ModSearchStore: searching', () => {
  it('searches once when the screen opens and keeps the results afterwards', async () => {
    const { store, api } = setup();
    await store.ensureLoaded();
    await store.ensureLoaded();
    expect(api.searchMods).toHaveBeenCalledTimes(1);
    expect(api.searchMods).toHaveBeenCalledWith(INSTANCE, { text: '', order: 'downloads', offset: 0, limit: 20 });
    expect(store.results.status).toBe('ready');
    expect(store.pageCount).toBe(3);
  });

  it('searches the text from the first page, trimmed', async () => {
    const { store, api } = setup();
    await store.goToPage(0);
    await store.goToPage(1);
    store.text = '  iris ';
    await store.search();
    expect(api.searchMods).toHaveBeenLastCalledWith(INSTANCE, { text: 'iris', order: 'downloads', offset: 0, limit: 20 });
    expect(store.page).toBe(0);
  });

  it('asks for the page by its offset and ignores pages that do not exist', async () => {
    const { store, api } = setup();
    await store.search();
    await store.goToPage(2);
    expect(api.searchMods).toHaveBeenLastCalledWith(INSTANCE, expect.objectContaining({ offset: 40 }));
    await store.goToPage(3);
    await store.goToPage(-1);
    expect(store.page).toBe(2);
  });

  it('changes the order from the first page', async () => {
    const { store, api } = setup();
    await store.search();
    await store.goToPage(1);
    await store.setOrder('newest');
    expect(api.searchMods).toHaveBeenLastCalledWith(INSTANCE, expect.objectContaining({ order: 'newest', offset: 0 }));
  });

  it('shows the error of the service and searches again on retry', async () => {
    let fails = true;
    const { store } = setup({
      searchMods: vi.fn(async () => {
        if (fails) throw new ApiError('mods.source_busy', { seconds: '5' });
        return results(1);
      }),
    });
    await store.search();
    expect(store.results).toMatchObject({ status: 'failed', error: { code: 'mods.source_busy', params: { seconds: '5' } } });
    fails = false;
    await store.retry();
    expect(store.results.status).toBe('ready');
  });

  it('keeps only the answer of the newest search', async () => {
    const resolvers: Array<(value: ModSearchResultsDto) => void> = [];
    const { store } = setup({ searchMods: vi.fn(() => new Promise<ModSearchResultsDto>((resolve) => resolvers.push(resolve))) });
    const first = store.search();
    const second = store.search();
    resolvers[1]?.(results(2));
    await second;
    resolvers[0]?.(results(99));
    await first;
    expect(store.results).toMatchObject({ status: 'ready', results: { total: 2 } });
  });

  it('forgets the results when it points at another instance', async () => {
    const { store } = setup();
    await store.search();
    store.setInstance('another');
    expect(store.results.status).toBe('idle');
    expect(store.page).toBe(0);
  });

  it('does not search without an instance', async () => {
    const { store, api } = setup();
    store.setInstance(null);
    await store.search();
    expect(api.searchMods).not.toHaveBeenCalled();
  });
});

describe('ModSearchStore: icons', () => {
  it('asks for an icon once and keeps it', async () => {
    const { store, api } = setup();
    store.requestIcon('id-sodium');
    store.requestIcon('id-sodium');
    expect(store.iconOf('id-sodium')).toEqual({ status: 'loading' });
    await vi.waitFor(() => expect(store.iconOf('id-sodium')?.status).toBe('ready'));
    expect(api.getModIcon).toHaveBeenCalledTimes(1);
  });

  it('shows a placeholder when the mod has no icon or it does not come', async () => {
    const { store } = setup({ getModIcon: vi.fn(async () => { throw new ApiError('mods.no_icon'); }) });
    store.requestIcon('id-appleskin');
    await vi.waitFor(() => expect(store.iconOf('id-appleskin')).toEqual({ status: 'none' }));
  });

  it('asks for a few icons at a time and the rest wait their turn', async () => {
    const resolvers: Array<() => void> = [];
    const getModIcon = vi.fn(() => new Promise<string>((resolve) => resolvers.push(() => resolve('data:x'))));
    const { store } = setup({ getModIcon });
    for (let index = 0; index < 8; index += 1) store.requestIcon(`id-${index}`);
    expect(getModIcon).toHaveBeenCalledTimes(4);
    resolvers.shift()?.();
    await vi.waitFor(() => expect(getModIcon).toHaveBeenCalledTimes(5));
  });
});

describe('ModSearchStore: detail', () => {
  it('shows the mod at once and fills in the version and what it needs', async () => {
    const { store, api } = setup({
      planModInstall: vi.fn(async () => ({
        entries: [
          { project: project('iris'), version: { id: 'v', number: '1', channel: 'release' as const, size: 1 }, reason: 'chosen' as const, required_by: [], action: { kind: 'install' as const } },
          { project: project('sodium'), version: { id: 'v', number: '1', channel: 'release' as const, size: 1 }, reason: 'dependency' as const, required_by: [{ id: 'id-iris', title: 'iris' }], action: { kind: 'install' as const } },
        ],
        skipped: [], download_bytes: 2, has_downloads: true,
      })),
    });
    const opening = store.openDetail(project('iris'));
    expect(store.detail).toMatchObject({ project: { slug: 'iris' }, detail: { status: 'loading' }, needs: null });
    await opening;
    expect(api.getMod).toHaveBeenCalledWith(INSTANCE, 'id-iris');
    expect(api.planModInstall).toHaveBeenCalledWith(INSTANCE, { kind: 'projects', project_ids: ['id-iris'] });
    expect(store.detail).toMatchObject({ detail: { status: 'ready' }, needs: [{ id: 'id-sodium', title: 'sodium' }] });
  });

  it('keeps the detail when what the mod needs cannot be known', async () => {
    const { store } = setup({ planModInstall: vi.fn(async () => { throw new ApiError('mods.source_unreachable'); }) });
    await store.openDetail(project('iris'));
    expect(store.detail).toMatchObject({ detail: { status: 'ready' }, needs: null });
  });

  it('shows the error when the detail cannot be read', async () => {
    const { store } = setup({ getMod: vi.fn(async () => { throw new ApiError('mods.unknown_project', { project: 'x' }); }) });
    await store.openDetail(project('iris'));
    expect(store.detail).toMatchObject({ detail: { status: 'failed', error: { code: 'mods.unknown_project' } } });
  });

  it('goes back to the results', async () => {
    const { store } = setup();
    await store.openDetail(project('iris'));
    store.closeDetail();
    expect(store.detail).toBeNull();
  });
});
