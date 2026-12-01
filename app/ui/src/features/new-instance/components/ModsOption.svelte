<script lang="ts">
  import { t } from '../../../lib/i18n';
  import { errorMessage } from '../../../lib/i18n/error-message';
  import type { NewInstanceStore } from '../new-instance.store.svelte';

  let { store }: { store: NewInstanceStore } = $props();

  const loaders = $derived(store.loaders);
  const suggested = $derived(store.suggestedVersion);
</script>

<!-- One sentence without jargon: "Choose for me" is the default and Fabric is the only loader today. -->
<div class="note" aria-live="polite">
  {#if loaders?.status === 'loading'}
    <p class="muted" role="status">{t('new_instance.mods.checking')}</p>
  {:else if store.hasNoLoader && store.selectedVersion}
    <p class="bad" role="alert">{t('loader.unsupported_version', { game: store.selectedVersion })}</p>
    {#if suggested}
      <button type="button" class="btn" onclick={() => store.selectVersion(suggested)}>
        {t('new_instance.mods.use_version', { version: suggested })}
      </button>
    {/if}
  {:else if loaders?.status === 'failed'}
    <p class="bad" role="alert">{errorMessage(loaders.error)}</p>
    <button type="button" class="btn" onclick={() => store.selectedVersion && store.loadLoaders(store.selectedVersion, true)}>
      {t('common.retry')}
    </button>
  {:else}
    <p>{t('new_instance.mods.explanation')}</p>
  {/if}
  {#if store.errors.loader}<p class="bad" role="alert">{errorMessage(store.errors.loader)}</p>{/if}
</div>

<style>
  .note { display: grid; gap: 8px; justify-items: start; margin-bottom: 14px; padding: 10px 12px; border-radius: 6px; background: var(--s2); }
  .bad { color: var(--poncho-hi); }
</style>
