<script lang="ts">
  import { currentLocale, t } from '../../../lib/i18n';
  import { errorMessage } from '../../../lib/i18n/error-message';
  import { formatMemory } from '../../../lib/format/format';
  import ErrorNotice from '../../../lib/ui/ErrorNotice.svelte';
  import type { NewInstanceStore } from '../new-instance.store.svelte';

  let { store }: { store: NewInstanceStore } = $props();

  const limits = $derived(store.limits);
  const nameError = $derived(store.errors.name);
  const memoryError = $derived(store.errors.memory);
</script>

<div class="field">
  <label for="instance-name">{t('new_instance.name_label')}</label>
  <input
    id="instance-name" type="text" bind:value={store.name} autocomplete="off" maxlength={limits?.max_name_length}
    aria-invalid={nameError !== undefined} aria-describedby="instance-name-hint"
  />
  <p id="instance-name-hint" class={['hint', nameError && 'hint--bad']} role={nameError ? 'alert' : undefined}>
    {nameError ? errorMessage(nameError) : t('new_instance.name_hint')}
  </p>
</div>

<div class="field">
  <label for="instance-memory">{t('new_instance.memory_label')}</label>
  <input
    id="instance-memory" type="text" inputmode="numeric" bind:value={store.memoryText} autocomplete="off"
    placeholder={limits ? String(limits.default_memory_mb) : undefined}
    aria-invalid={memoryError !== undefined} aria-describedby="instance-memory-hint"
  />
  <p id="instance-memory-hint" class={['hint', memoryError && 'hint--bad']} role={memoryError ? 'alert' : undefined}>
    {#if memoryError}
      {errorMessage(memoryError)}
    {:else if limits}
      {t('new_instance.memory_hint', {
        default: formatMemory(limits.default_memory_mb, currentLocale),
        min: limits.min_memory_mb,
        max: limits.max_memory_mb,
      })}
    {/if}
  </p>
</div>

<p class="summary">
  <span class="chip">{store.selectedVersion}</span>
  <span class="chip">{t('library.loader.vanilla')}</span>
</p>
{#if store.errors.general}<ErrorNotice error={store.errors.general} onretry={() => store.submit()} />{/if}

<style>
  .summary { display: flex; gap: 6px; padding: 12px; background: var(--bg); border-radius: 6px; }
</style>
