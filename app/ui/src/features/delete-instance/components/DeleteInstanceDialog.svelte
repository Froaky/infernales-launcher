<script lang="ts">
  import { t } from '../../../lib/i18n';
  import Dialog from '../../../lib/ui/Dialog.svelte';
  import ErrorNotice from '../../../lib/ui/ErrorNotice.svelte';
  import type { DeleteInstanceStore } from '../delete-instance.store.svelte';

  let { store }: { store: DeleteInstanceStore } = $props();
</script>

<Dialog open={store.target !== null} titleId="delete-title" onclose={() => store.cancel()}>
  <h2 id="delete-title">{t('delete.title')}</h2>
  <p class="sentence">{t('delete.question', { name: store.target?.label ?? '' })}</p>
  <p class="warning"><strong>{t('delete.worlds_lost')}</strong> {t('delete.irreversible')}</p>
  {#if store.error}<ErrorNotice error={store.error} />{/if}
  <div class="actions">
    <button type="button" class="btn" onclick={() => store.cancel()} disabled={store.isDeleting}>
      {t('common.cancel')}
    </button>
    <button type="button" class="btn btn--red" onclick={() => store.confirm()} disabled={store.isDeleting}>
      {t('delete.confirm')}
    </button>
  </div>
</Dialog>

<style>
  .sentence { margin: 8px 0 12px; font-size: 17px; overflow-wrap: anywhere; }
  .warning { padding: 12px 14px; border-radius: 6px; background: var(--warn-wash); border: 1px solid var(--warn); margin-bottom: 14px; }
  .actions { display: flex; justify-content: flex-end; gap: 10px; margin-top: 18px; }
</style>
