<script lang="ts">
  import { untrack } from 'svelte';

  import { t } from '../../../lib/i18n';
  import { errorMessage } from '../../../lib/i18n/error-message';
  import type { AccountStore } from '../account.store.svelte';

  let { store }: { store: AccountStore } = $props();

  // The field starts with the saved name once; later changes of the account must not overwrite typing.
  let name = $state(untrack(() => store.account?.name ?? ''));
  const hasError = $derived(store.saveError !== null);

  function submit(event: SubmitEvent): void {
    event.preventDefault();
    void store.save(name);
  }
</script>

<div id="panel-offline" role="tabpanel" aria-labelledby="tab-offline">
<form onsubmit={submit}>
  <div class="field">
    <label for="player-name">{t('account.name_label')}</label>
    <input
      id="player-name" type="text" bind:value={name} autocomplete="off" spellcheck="false"
      aria-invalid={hasError} aria-describedby="player-name-hint"
    />
    <p id="player-name-hint" class={['hint', hasError && 'hint--bad']} role={hasError ? 'alert' : undefined}>
      {store.saveError ? errorMessage(store.saveError) : t('account.name_hint')}
    </p>
  </div>
  <p class="hint">{t('account.offline_explanation')}</p>
  <div class="actions">
    <button type="button" class="btn" onclick={() => store.closeDialog()}>{t('common.cancel')}</button>
    <button type="submit" class="btn btn--red" disabled={store.isSaving}>{t('common.save')}</button>
  </div>
</form>
</div>

<style>
  .actions { display: flex; justify-content: flex-end; gap: 10px; margin-top: 18px; }
</style>
