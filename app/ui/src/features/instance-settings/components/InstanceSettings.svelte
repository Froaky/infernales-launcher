<script lang="ts">
  import { untrack } from 'svelte';

  import type { InstanceDto } from '../../../lib/api';
  import { t } from '../../../lib/i18n';
  import ErrorNotice from '../../../lib/ui/ErrorNotice.svelte';
  import type { InstanceSettingsStore } from '../instance-settings.store.svelte';
  import ArgumentsField from './ArgumentsField.svelte';
  import DisplayField from './DisplayField.svelte';
  import MemoryField from './MemoryField.svelte';

  interface Props {
    instance: InstanceDto;
    store: InstanceSettingsStore;
    /** Whether the instance installs, repairs or plays: its settings cannot change then. */
    isLocked: boolean;
  }

  let { instance, store, isLocked }: Props = $props();

  // Shows this instance; the store keeps the draft while it stays the same one. `bind` reads and
  // writes the draft, so only `instance` is tracked here.
  $effect(() => {
    const current = instance;
    untrack(() => store.bind(current));
  });

  const draft = $derived(store.draft);
  const isSaving = $derived(store.status === 'saving');
</script>

<details class="settings">
  <summary>{t('instance_settings.title')}</summary>
  {#if draft}
    <!-- novalidate: the core's own translated errors are shown, not the browser's bubble. -->
    <form novalidate onsubmit={(event) => { event.preventDefault(); void store.save(); }}>
      <fieldset disabled={isLocked || isSaving}>
        <MemoryField valueMb={draft.memoryMb} limits={store.limits} error={store.errors.memory} onchange={(megabytes) => store.edit({ memoryMb: megabytes })} />
        <DisplayField {draft} limits={store.limits} error={store.errors.display} onchange={(changes) => store.edit(changes)} />
        <ArgumentsField text={draft.argumentsText} limits={store.limits} error={store.errors.arguments} onchange={(text) => store.edit({ argumentsText: text })} />
      </fieldset>
      {#if isLocked}<p class="hint" id="settings-locked">{t('instance_settings.locked')}</p>{/if}
      {#if store.errors.general}<ErrorNotice error={store.errors.general} />{/if}
      <div class="actions">
        <button type="submit" class="btn btn--red" disabled={isLocked || isSaving || !store.isChanged}>
          {isSaving ? t('instance_settings.saving') : t('common.save')}
        </button>
        <button type="button" class="btn" disabled={isSaving || !store.isChanged} onclick={() => store.reset()}>
          {t('instance_settings.discard')}
        </button>
        <span class="muted" role="status">{store.status === 'saved' ? t('instance_settings.saved') : ''}</span>
      </div>
      <p class="hint">{t('instance_settings.applies_next')}</p>
    </form>
  {/if}
</details>

<style>
  .settings { border: 1px solid var(--line); border-radius: 8px; background: var(--s1); }
  summary { padding: 11px 14px; font-weight: 700; cursor: pointer; }
  form { padding: 4px 14px 14px; display: grid; gap: 10px; }
  fieldset { border: 0; padding: 0; margin: 0; min-width: 0; }
  fieldset:disabled { opacity: 0.6; }
  .actions { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; }
</style>
