<script lang="ts">
  import { getLocale, t } from '../../../lib/i18n';
  import { formatSize } from '../../../lib/format/format';
  import ErrorNotice from '../../../lib/ui/ErrorNotice.svelte';
  import PlayProgress from '../../play/components/PlayProgress.svelte';
  import type { InstallTrayStore } from '../install-tray.store.svelte';
  import { summarizePlan } from '../plan-summary';
  import TrayPlan from './TrayPlan.svelte';
  import TrayResult from './TrayResult.svelte';

  let { store }: { store: InstallTrayStore } = $props();

  const state = $derived(store.state);
  const plan = $derived(
    state.phase === 'ready' || state.phase === 'installing' || state.phase === 'cancelled' || state.phase === 'install-failed' ? state.plan : null,
  );
  const summary = $derived(plan ? summarizePlan(plan) : null);
  const canEdit = $derived(state.phase === 'ready');
</script>

<aside class="tray" data-phase={state.phase} aria-labelledby="tray-title" aria-busy={state.phase === 'planning' || state.phase === 'installing'}>
  <div class="franja franja--fina"></div>
  <div class="body">
    <h2 id="tray-title">{t('mods.tray.title')}</h2>

    {#if state.phase === 'idle'}
      <p class="muted">{t('mods.tray.empty')}</p>
    {:else if state.phase === 'planning'}
      <p class="muted" role="status">{t('mods.tray.planning')}</p>
    {:else if state.phase === 'plan-failed'}
      <ErrorNotice error={state.error} onretry={() => store.retryPlan()} />
      <button type="button" class="btn" onclick={() => store.clear()}>{t('mods.tray.clear')}</button>
    {:else if state.phase === 'up-to-date'}
      <p role="status">{t('mods.tray.up_to_date')}</p>
      <button type="button" class="btn" onclick={() => store.dismiss()}>{t('common.close')}</button>
    {:else if state.phase === 'done'}
      <TrayResult report={state.report} ondismiss={() => store.dismiss()} />
    {:else if plan}
      <TrayPlan {plan} onremove={canEdit ? (entry) => store.removePick([entry.project.id, entry.project.slug]) : undefined} />

      {#if state.phase === 'installing'}
        <PlayProgress
          progress={state.progress} isCancelling={state.isCancelling} canCancel={state.operationId !== null}
          oncancel={() => store.cancel()}
        />
      {:else}
        {#if state.phase === 'cancelled'}<p class="notice" role="status">{t('mods.tray.cancelled')}</p>{/if}
        {#if state.phase === 'install-failed'}<ErrorNotice error={state.error} onretry={() => store.confirm()} />{/if}
        <div class="actions">
          <button type="button" class="btn" onclick={() => store.clear()}>{t('mods.tray.clear')}</button>
          <button type="button" class="btn btn--red" data-action="install" disabled={!summary?.hasChanges} onclick={() => store.confirm()}>
            {summary
              ? t(summary.changes === 1 ? 'mods.tray.install_one' : 'mods.tray.install_other', { count: summary.changes, size: formatSize(summary.bytes, getLocale()) })
              : t('mods.tray.install')}
          </button>
        </div>
      {/if}
    {/if}
  </div>
</aside>

<style>
  .tray { display: flex; flex-direction: column; min-height: 0; background: var(--s1); border-left: 1px solid var(--line); }
  .body { padding: 16px 18px; overflow: auto; display: grid; grid-template-columns: minmax(0, 1fr); gap: 12px; align-content: start; flex: 1; }
  h2 { font-size: 34px; line-height: 1; }
  .actions { display: flex; justify-content: space-between; gap: 8px; position: sticky; bottom: 0; background: var(--s1); padding-top: 8px; }
  .notice { padding: 8px 10px; border-radius: 6px; background: var(--warn-wash); font-size: 13.5px; }
</style>
