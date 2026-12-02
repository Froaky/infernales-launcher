<script lang="ts">
  import { getLocale, t } from '../../../lib/i18n';
  import Dialog from '../../../lib/ui/Dialog.svelte';
  import { backupTime } from '../tuning-logic';
  import type { TuningStore } from '../tuning.store.svelte';

  let { store }: { store: TuningStore } = $props();

  const isOpen = $derived(store.undoPhase !== 'idle');
  const isUndoing = $derived(store.undoPhase === 'undoing');
  const taken = $derived(store.report?.last_backup?.taken_at ?? null);
  const when = $derived(taken === null ? '' : backupTime(taken, getLocale()));
</script>

<Dialog open={isOpen} titleId="my-pc-undo-title" onclose={() => store.cancelUndo()}>
  <h2 id="my-pc-undo-title">{t('my_pc.undo_dialog.title')}</h2>
  <p>{t('my_pc.undo_dialog.text', { name: store.instance?.name ?? '', when })}</p>
  <p class="muted">{t('my_pc.undo_dialog.lost')}</p>
  <div class="actions">
    <button type="button" class="btn" disabled={isUndoing} onclick={() => store.cancelUndo()}>{t('common.cancel')}</button>
    <button type="button" class="btn btn--red" data-action="confirm-undo" disabled={isUndoing} onclick={() => void store.confirmUndo()}>
      {isUndoing ? t('my_pc.undo_dialog.undoing') : t('my_pc.undo_dialog.confirm')}
    </button>
  </div>
</Dialog>

<style>
  p { margin-top: 10px; }
  .actions { display: flex; justify-content: flex-end; gap: 8px; margin-top: 18px; }
</style>
