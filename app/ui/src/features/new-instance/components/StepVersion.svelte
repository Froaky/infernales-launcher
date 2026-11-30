<script lang="ts">
  import { t } from '../../../lib/i18n';
  import ErrorNotice from '../../../lib/ui/ErrorNotice.svelte';
  import type { NewInstanceStore } from '../new-instance.store.svelte';
  import { VERSION_FILTERS } from '../version-list';
  import VersionList from './VersionList.svelte';

  let { store }: { store: NewInstanceStore } = $props();

  const versions = $derived(store.versions);
</script>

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
{#if store.errors.version}<ErrorNotice error={store.errors.version} />{/if}

<style>
  .filters { display: flex; gap: 6px; margin-bottom: 10px; }
  .filters .btn[aria-pressed='true'] { background: var(--poncho); border-color: var(--poncho); color: var(--lana); }
  .state { padding: 24px 0; }
</style>
