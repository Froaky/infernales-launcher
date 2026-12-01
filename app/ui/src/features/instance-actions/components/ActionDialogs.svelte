<script lang="ts">
  import { t } from '../../../lib/i18n';
  import { errorMessage } from '../../../lib/i18n/error-message';
  import Dialog from '../../../lib/ui/Dialog.svelte';
  import type { InstanceActionsStore } from '../instance-actions.store.svelte';

  let { store }: { store: InstanceActionsStore } = $props();

  const dialog = $derived(store.dialog);
  const isNameDialog = $derived(dialog?.kind === 'rename' || dialog?.kind === 'duplicate');
  const kind = $derived(dialog?.kind ?? 'rename');
</script>

<!-- One dialog for the three actions: the name field only exists for rename and duplicate. -->
<Dialog open={dialog !== null} titleId="action-title" onclose={() => store.cancel()}>
  <h2 id="action-title">{t(`instance_actions.${kind}_title`)}</h2>

  {#if dialog?.kind === 'repair'}
    <p class="sentence">{t('instance_actions.repair_question', { name: dialog.name })}</p>
    <p class="note">{t('instance_actions.repair_text')}</p>
  {:else if isNameDialog}
    {#if dialog?.kind === 'duplicate'}
      <p class="note">{t('instance_actions.duplicate_text', { name: dialog.originalName })}</p>
    {/if}
    <form id="action-form" onsubmit={(event) => { event.preventDefault(); void store.confirm(); }}>
      <div class="field">
        <label for="action-name">{t(`instance_actions.${kind}_label`)}</label>
        <!-- svelte-ignore a11y_autofocus -->
        <input
          id="action-name" type="text" bind:value={store.name} autocomplete="off" autofocus
          disabled={store.isWorking} aria-invalid={store.error !== null} aria-describedby="action-hint"
        />
        <p id="action-hint" class={['hint', store.error && 'hint--bad']} role={store.error ? 'alert' : undefined}>
          {store.error ? errorMessage(store.error) : t('new_instance.name_hint')}
        </p>
      </div>
    </form>
  {/if}

  <div class="buttons">
    <button type="button" class="btn" onclick={() => store.cancel()} disabled={store.isWorking}>{t('common.cancel')}</button>
    <button
      type={isNameDialog ? 'submit' : 'button'} form={isNameDialog ? 'action-form' : undefined}
      class="btn btn--red" disabled={store.isWorking} onclick={isNameDialog ? undefined : () => store.confirm()}
    >
      {store.isWorking ? t(`instance_actions.${kind}_working`) : t(`instance_actions.${kind}_confirm`)}
    </button>
  </div>
</Dialog>

<style>
  .sentence { margin: 8px 0 12px; font-size: 17px; overflow-wrap: anywhere; }
  .note { padding: 11px 13px; border-radius: 6px; background: var(--shade); margin-bottom: 14px; }
  .buttons { display: flex; justify-content: flex-end; gap: 10px; margin-top: 18px; }
</style>
