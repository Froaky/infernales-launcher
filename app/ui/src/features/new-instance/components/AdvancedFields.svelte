<script lang="ts">
  import { getLocale, t } from '../../../lib/i18n';
  import { errorMessage } from '../../../lib/i18n/error-message';
  import { formatMemory } from '../../../lib/format/format';
  import type { NewInstanceStore } from '../new-instance.store.svelte';

  let { store }: { store: NewInstanceStore } = $props();

  const limits = $derived(store.limits);
  const memoryError = $derived(store.errors.memory);
</script>

<details class="advanced" open={store.isAdvancedOpen} ontoggle={(event) => (store.isAdvancedOpen = event.currentTarget.open)}>
  <summary>{t('new_instance.advanced')}</summary>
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
          default: formatMemory(limits.default_memory_mb, getLocale()),
          min: limits.min_memory_mb,
          max: limits.max_memory_mb,
        })}
      {/if}
    </p>
    <p class="hint">{t('new_instance.my_pc_hint')}</p>
  </div>
  {#if store.kind === 'mods'}
    <div class="field">
      <label for="loader-pick">{t('new_instance.loader_label')}</label>
      <select id="loader-pick" bind:value={store.loaderPick}>
        <option value="auto">{t('new_instance.loader.auto')}</option>
        <option value="fabric">{t('new_instance.loader.fabric')}</option>
      </select>
    </div>
  {/if}
</details>

<style>
  .advanced { margin-top: 4px; }
  summary { cursor: pointer; font-weight: 600; padding: 6px 0; }
  .advanced[open] summary { margin-bottom: 8px; }
  select {
    width: 100%; padding: 10px 12px; background: var(--bg); color: var(--text);
    border: 1px solid var(--line); border-radius: 4px; font: inherit;
  }
</style>
