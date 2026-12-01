<script lang="ts">
  import { t } from '../../../lib/i18n';
  import ErrorNotice from '../../../lib/ui/ErrorNotice.svelte';
  import type { NewInstanceStore } from '../new-instance.store.svelte';
  import { VERSION_FILTERS } from '../version-list';
  import VersionList from './VersionList.svelte';

  let { store }: { store: NewInstanceStore } = $props();

  const versions = $derived(store.versions);
  const chosen = $derived(
    versions.status === 'ready' ? versions.versions.find((version) => version.id === store.selectedVersion) : undefined,
  );
</script>

<div class="field">
  <span class="label">{t('new_instance.version_label')}</span>
  <div class="current">
    {#if store.selectedVersion}
      <b>{store.selectedVersion}</b>
      {#if chosen}<span class="chip">{t(`versions.kind.${chosen.kind}`)}</span>{/if}
    {:else if versions.status !== 'failed'}
      <span class="muted" role="status">{t('versions.loading')}</span>
    {/if}
    <button
      type="button" class="btn change" aria-expanded={store.isVersionPickerOpen} aria-controls="version-picker"
      onclick={() => store.toggleVersionPicker()}
    >{t('new_instance.change_version')}</button>
  </div>

  {#if store.isVersionPickerOpen}
    <div id="version-picker" class="picker">
      <div class="filters" role="group" aria-label={t('new_instance.filter_label')}>
        {#each VERSION_FILTERS as filter (filter)}
          <button type="button" class="btn" aria-pressed={store.filter === filter} onclick={() => store.setFilter(filter)}>
            {t(`new_instance.filter.${filter}`)}
          </button>
        {/each}
      </div>
      {#if versions.status === 'loading'}
        <p class="muted state" role="status">{t('versions.loading')}</p>
      {:else if versions.status === 'failed'}
        <ErrorNotice error={versions.error} onretry={() => store.loadVersions(store.filter, true)} />
      {:else if versions.versions.length === 0}
        <p class="muted state">{t('versions.empty')}</p>
      {:else}
        <VersionList versions={versions.versions} selectedId={store.selectedVersion} onselect={(id) => store.selectVersion(id)} />
      {/if}
    </div>
  {:else if versions.status === 'failed'}
    <ErrorNotice error={versions.error} onretry={() => store.loadVersions(store.filter, true)} />
  {/if}
  {#if store.errors.version}<ErrorNotice error={store.errors.version} />{/if}
</div>

<style>
  .label { font-weight: 600; font-size: 14px; }
  .current { display: flex; align-items: center; gap: 10px; padding: 8px 12px; background: var(--bg); border: 1px solid var(--line); border-radius: 4px; }
  .current b { font-family: var(--f-display); font-weight: 800; font-size: 24px; line-height: 1; }
  .change { margin-left: auto; padding: 5px 12px; font-size: 13.5px; }
  .picker { margin-top: 6px; }
  .filters { display: flex; gap: 6px; margin-bottom: 10px; }
  .filters .btn[aria-pressed='true'] { background: var(--poncho); border-color: var(--poncho); color: var(--lana); }
  .state { padding: 24px 0; }
</style>
