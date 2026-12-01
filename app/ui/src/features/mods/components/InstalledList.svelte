<script lang="ts">
  import type { InstalledModEntryDto } from '../../../lib/api';
  import { getLocale, t } from '../../../lib/i18n';
  import { formatSize } from '../../../lib/format/format';
  import ErrorNotice from '../../../lib/ui/ErrorNotice.svelte';
  import type { InstalledModsStore } from '../installed-mods.store.svelte';
  import { dependentTitles } from '../removal';

  interface Props {
    store: InstalledModsStore;
    /** Mods are being installed in this instance, so nothing can be removed or updated now. */
    isLocked: boolean;
    onupdateall: () => void;
  }

  let { store, isLocked, onupdateall }: Props = $props();

  const state = $derived(store.state);

  function reason(entry: InstalledModEntryDto, all: readonly InstalledModEntryDto[]): string {
    const needed = dependentTitles(all, entry.installed.project_id);
    if (entry.installed.reason === 'chosen') {
      return needed.length > 0 ? t('mods.installed.reason_chosen_and_needed', { mods: needed.join(', ') }) : t('mods.installed.reason_chosen');
    }
    return needed.length > 0 ? t('mods.installed.reason_needed_by', { mods: needed.join(', ') }) : t('mods.installed.reason_dependency');
  }
</script>

{#if state.status === 'failed'}
  <ErrorNotice error={state.error} onretry={() => store.load()} />
{:else if state.status === 'idle' || (state.status === 'loading')}
  <p class="muted" role="status">{t('mods.installed.loading')}</p>
{:else}
  {@const mods = state.mods}
  <div class="head">
    <p class="muted">{t(mods.installed.length === 1 ? 'mods.installed.count_one' : 'mods.installed.count_other', { count: mods.installed.length })}</p>
    <button type="button" class="btn" disabled={isLocked || mods.installed.length === 0} onclick={onupdateall}>{t('mods.installed.update_all')}</button>
  </div>
  {#if isLocked}<p class="hint">{t('mods.installed.locked')}</p>{/if}

  {#if mods.installed.length === 0}
    <p class="muted empty">{t('mods.installed.empty')}</p>
  {:else}
    <ul class="list">
      {#each mods.installed as entry (entry.installed.project_id)}
        <li class="row" data-mod={entry.installed.slug}>
          <div class="text">
            <b>{entry.installed.title}</b>
            <span class="muted">{t('mods.installed.version', { number: entry.installed.version_number })} · {formatSize(entry.installed.size, getLocale())}</span>
            <span class="muted why">{reason(entry, mods.installed)}</span>
            {#if !entry.is_present}<span class="chip chip--warn">{t('mods.installed.missing')}</span>{/if}
          </div>
          <button type="button" class="btn btn--danger" data-action="remove" disabled={isLocked} aria-label={t('mods.installed.remove_label', { name: entry.installed.title })} onclick={() => store.askRemoval([entry.installed.project_id])}>
            {t('mods.installed.remove')}
          </button>
        </li>
      {/each}
    </ul>
  {/if}

  {#if mods.external.length > 0}
    <h3>{t('mods.installed.external_title')}</h3>
    <p class="hint">{t('mods.installed.external_text')}</p>
    <ul class="list">
      {#each mods.external as file (file.name)}
        <li class="row" data-external={file.name}>
          <div class="text">
            <b class="mono">{file.name}</b>
            <span class="muted">{formatSize(file.size, getLocale())}</span>
            <span class="chip">{t('mods.installed.external_tag')}</span>
          </div>
        </li>
      {/each}
    </ul>
  {/if}
{/if}

<style>
  .head { display: flex; align-items: center; justify-content: space-between; gap: 10px; margin-bottom: 10px; }
  .empty { padding: 20px 0; max-width: 56ch; }
  h3 { font-family: var(--f-display); font-weight: 800; font-size: 28px; margin: 22px 0 4px; }
  .list { list-style: none; margin: 8px 0 0; padding: 0; border: 1px solid var(--line); border-radius: 8px; background: var(--s1); overflow: hidden; }
  .row { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 10px 16px; border-top: 1px solid var(--line); }
  .row:first-child { border-top: 0; }
  .text { display: flex; flex-wrap: wrap; gap: 4px 12px; align-items: center; min-width: 0; }
  .text b { font-family: var(--f-display); font-weight: 800; font-size: 22px; }
  .text b.mono { font-family: var(--f-mono); font-size: 14px; font-weight: 600; }
  .why { flex-basis: 100%; font-size: 13.5px; }
</style>
