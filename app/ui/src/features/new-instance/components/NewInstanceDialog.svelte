<script lang="ts">
  import { tick } from 'svelte';

  import { t } from '../../../lib/i18n';
  import { errorMessage } from '../../../lib/i18n/error-message';
  import Dialog from '../../../lib/ui/Dialog.svelte';
  import ErrorNotice from '../../../lib/ui/ErrorNotice.svelte';
  import type { NewInstanceStore } from '../new-instance.store.svelte';
  import AdvancedFields from './AdvancedFields.svelte';
  import KindPicker from './KindPicker.svelte';
  import ModsOption from './ModsOption.svelte';
  import VersionField from './VersionField.svelte';

  let { store }: { store: NewInstanceStore } = $props();

  // The quick path starts at the one thing to type: the player name, while there is no account.
  $effect(() => {
    if (store.isOpen && store.needsPlayerName) void tick().then(() => document.getElementById('player-name')?.focus());
  });

  const nameError = $derived(store.errors.name);
  const playerError = $derived(store.errors.player);

  function submit(event: SubmitEvent): void {
    event.preventDefault();
    void store.submit();
  }
</script>

<Dialog open={store.isOpen} titleId="new-instance-title" onclose={() => store.close()}>
  <form onsubmit={submit}>
    <h2 id="new-instance-title">{t('new_instance.title')}</h2>
    <p class="sub muted">{t('new_instance.subtitle')}</p>

    <KindPicker kind={store.kind} onchange={(kind) => store.setKind(kind)} />
    {#if store.kind === 'mods'}<ModsOption {store} />{/if}
    <VersionField {store} />

    <div class="field">
      <label for="instance-name">{t('new_instance.name_label')}</label>
      <input
        id="instance-name" type="text" bind:value={store.name} autocomplete="off" maxlength={store.limits?.max_name_length}
        aria-invalid={nameError !== undefined} aria-describedby="instance-name-hint"
      />
      <p id="instance-name-hint" class={['hint', nameError && 'hint--bad']} role={nameError ? 'alert' : undefined}>
        {nameError ? errorMessage(nameError) : t('new_instance.name_hint')}
      </p>
    </div>

    {#if store.needsPlayerName}
      <div class="field">
        <label for="player-name">{t('account.name_label')}</label>
        <input
          id="player-name" type="text" bind:value={store.playerName} autocomplete="off" spellcheck="false"
          aria-invalid={playerError !== undefined} aria-describedby="player-name-hint"
        />
        <p id="player-name-hint" class={['hint', playerError && 'hint--bad']} role={playerError ? 'alert' : undefined}>
          {playerError ? errorMessage(playerError) : t('account.name_hint')}
        </p>
      </div>
    {/if}

    <AdvancedFields {store} />
    {#if store.errors.general}<ErrorNotice error={store.errors.general} onretry={() => store.submit()} />{/if}

    <div class="actions">
      <button type="button" class="btn" onclick={() => store.close()} disabled={store.isSaving}>{t('common.cancel')}</button>
      <button type="submit" class="btn btn--red" disabled={!store.canSubmit}>
        {store.intent === 'mods' ? t('new_instance.create_and_mods') : t('new_instance.create_and_play')}
      </button>
    </div>
  </form>
</Dialog>

<style>
  .sub { margin-bottom: 14px; }
  /* On a short window the buttons stay in reach while the form scrolls. */
  .actions {
    display: flex; justify-content: space-between; gap: 10px; margin-top: 14px; padding: 12px 0 2px;
    position: sticky; bottom: 0; background: var(--s1); border-top: 1px solid var(--line);
  }
</style>
