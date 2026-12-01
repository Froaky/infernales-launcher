<script lang="ts">
  import { t } from '../../../lib/i18n';
  import { errorMessage } from '../../../lib/i18n/error-message';
  import Dialog from '../../../lib/ui/Dialog.svelte';
  import ErrorNotice from '../../../lib/ui/ErrorNotice.svelte';
  import type { InstalledModsStore } from '../installed-mods.store.svelte';
  import { distinctDependents } from '../removal';

  let { store }: { store: InstalledModsStore } = $props();

  const removal = $derived(store.removal);
  const names = (items: readonly { title: string }[]) => items.map((item) => item.title).join(', ');
</script>

<Dialog open={removal !== null} titleId="mods-remove-title" onclose={() => store.cancelRemoval()}>
  <h2 id="mods-remove-title">{t('mods.remove.title')}</h2>
  {#if removal?.phase === 'planning'}
    <p class="muted" role="status">{t('mods.remove.planning')}</p>
  {:else if removal?.phase === 'failed'}
    <ErrorNotice error={removal.error} />
    <div class="actions"><button type="button" class="btn" onclick={() => store.cancelRemoval()}>{t('common.close')}</button></div>
  {:else if removal?.phase === 'asking' || removal?.phase === 'removing'}
    {@const plan = removal.plan}
    {@const isRemoving = removal.phase === 'removing'}
    {#if plan.is_allowed}
      <p>{t('mods.remove.question', { names: names(plan.requested) })}</p>
      <p class="muted note">{t('mods.remove.note')}</p>
      {#if plan.orphans.length > 0 && removal.phase === 'asking'}
        <label class="check">
          <input type="checkbox" checked={removal.withOrphans} onchange={(event) => store.setWithOrphans(event.currentTarget.checked)} />
          <span>{t('mods.remove.orphans', { names: names(plan.orphans) })}</span>
        </label>
      {/if}
    {:else}
      {@const dependents = distinctDependents(plan.blocked)}
      <p role="alert">{t('mods.remove.blocked', { names: names(plan.blocked.map((item) => item.project)), dependents: names(dependents) })}</p>
      <p class="muted note">{t('mods.remove.blocked_choice')}</p>
    {/if}
    {#if removal.phase === 'asking' && removal.error}<p class="hint hint--bad" role="alert">{errorMessage(removal.error)}</p>{/if}
    <div class="actions">
      <button type="button" class="btn" data-action="keep" disabled={isRemoving} onclick={() => store.cancelRemoval()}>
        {plan.is_allowed ? t('common.cancel') : t('mods.remove.keep')}
      </button>
      {#if plan.is_allowed}
        <button type="button" class="btn btn--danger" data-action="confirm-removal" disabled={isRemoving} onclick={() => store.confirmRemoval()}>
          {isRemoving ? t('mods.remove.removing') : t('mods.remove.confirm')}
        </button>
      {:else if removal.phase === 'asking'}
        <button type="button" class="btn btn--danger" data-action="include-dependents" onclick={() => store.includeDependents()}>
          {t('mods.remove.also', { dependents: names(distinctDependents(plan.blocked)) })}
        </button>
      {/if}
    </div>
  {/if}
</Dialog>

<style>
  .note { margin-top: 8px; }
  .check { display: flex; gap: 10px; align-items: flex-start; margin-top: 14px; padding: 10px 12px; background: var(--bg); border-radius: 6px; cursor: pointer; }
  .check input { margin-top: 3px; accent-color: var(--poncho); }
  .actions { display: flex; justify-content: space-between; gap: 10px; margin-top: 18px; }
</style>
