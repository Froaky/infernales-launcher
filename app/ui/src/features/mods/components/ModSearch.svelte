<script lang="ts">
  import type { InstanceDto, ModProjectDto, ModSortDto } from '../../../lib/api';
  import { t } from '../../../lib/i18n';
  import ErrorNotice from '../../../lib/ui/ErrorNotice.svelte';
  import type { InstallTrayStore } from '../install-tray.store.svelte';
  import type { ModSearchStore } from '../mod-search.store.svelte';
  import { pageRange } from '../search-page';
  import ModRow from './ModRow.svelte';

  interface Props {
    instance: InstanceDto;
    search: ModSearchStore;
    tray: InstallTrayStore;
  }

  let { instance, search, tray }: Props = $props();

  const ORDERS: readonly ModSortDto[] = ['downloads', 'relevance', 'follows', 'newest', 'updated'];
  const results = $derived(search.results);
  const range = $derived(results.status === 'ready' ? pageRange(search.page, results.results.total) : null);

  function submit(event: SubmitEvent): void {
    event.preventDefault();
    void search.search();
  }

  function isInstalled(project: ModProjectDto): boolean {
    return results.status === 'ready' && results.results.installed.includes(project.id);
  }
</script>

<form class="bar" role="search" onsubmit={submit}>
  <div class="field">
    <label for="mods-search-text">{t('mods.search.label')}</label>
    <input id="mods-search-text" type="search" bind:value={search.text} autocomplete="off" placeholder={t('mods.search.placeholder')} />
  </div>
  <div class="field">
    <label for="mods-search-order">{t('mods.search.order')}</label>
    <select id="mods-search-order" value={search.order} onchange={(event) => search.setOrder(event.currentTarget.value as ModSortDto)}>
      {#each ORDERS as order (order)}<option value={order}>{t(`mods.sort.${order}`)}</option>{/each}
    </select>
  </div>
  <button type="submit" class="btn btn--red">{t('mods.search.submit')}</button>
</form>
<p class="hint scope">{t('mods.search.scope', { version: instance.version, loader: t(`library.loader.${instance.loader}`) })}</p>

{#if results.status === 'failed'}
  <ErrorNotice error={results.error} onretry={() => search.retry()} />
{:else if results.status === 'idle' || (results.status === 'loading' && range === null)}
  <p class="muted state" role="status">{t('mods.search.loading')}</p>
{:else if results.status === 'ready' && results.results.hits.length === 0}
  <p class="muted state">{t('mods.search.empty')}</p>
{:else if results.status === 'ready' || results.status === 'loading'}
  <ul class="list" aria-busy={results.status === 'loading'}>
    {#if results.status === 'ready'}
      {#each results.results.hits as project (project.id)}
        <ModRow
          {project} {search} isInstalled={isInstalled(project)} isPicked={tray.isPicked([project.id, project.slug])}
          onopen={() => search.openDetail(project)} onadd={() => tray.addPick(project.id)}
          onremove={() => tray.removePick([project.id, project.slug])}
        />
      {/each}
    {/if}
  </ul>
  <nav class="pages" aria-label={t('mods.search.pages')}>
    {#if range}<span class="muted" role="status">{t('mods.search.range', range)}</span>{/if}
    <button type="button" class="btn" disabled={search.page === 0 || results.status === 'loading'} onclick={() => search.goToPage(search.page - 1)}>{t('mods.search.prev')}</button>
    <span aria-hidden="true">{search.page + 1} / {search.pageCount}</span>
    <button type="button" class="btn" disabled={search.page + 1 >= search.pageCount || results.status === 'loading'} onclick={() => search.goToPage(search.page + 1)}>{t('mods.search.next')}</button>
  </nav>
{/if}

<style>
  .bar { display: flex; gap: 10px; align-items: end; flex-wrap: wrap; }
  .bar .field { margin-bottom: 0; }
  .bar .field:first-child { flex: 1; min-width: 200px; }
  .bar select {
    padding: 10px 12px; background: var(--bg); color: var(--text); border: 1px solid var(--line);
    border-radius: 4px; font: inherit;
  }
  .scope { margin: 8px 0 12px; }
  .state { padding: 24px 0; }
  .list { list-style: none; margin: 0; padding: 0; border: 1px solid var(--line); border-radius: 8px; background: var(--s1); overflow: hidden; }
  .list[aria-busy='true'] { opacity: 0.6; }
  .pages { display: flex; align-items: center; justify-content: flex-end; gap: 10px; margin-top: 12px; }
  .pages .muted { margin-right: auto; }
</style>
