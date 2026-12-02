<script lang="ts">
  import type { InstanceDto } from '../../../lib/api';
  import { getLocale, t } from '../../../lib/i18n';
  import ErrorNotice from '../../../lib/ui/ErrorNotice.svelte';
  import InstancePicker from '../../mods/components/InstancePicker.svelte';
  import { backupTime, hasChanges, needsLoader } from '../tuning-logic';
  import type { TuningStore } from '../tuning.store.svelte';
  import ActionError from './ActionError.svelte';
  import OutcomeNotice from './OutcomeNotice.svelte';
  import Section from './Section.svelte';
  import TuningTable from './TuningTable.svelte';

  interface Props {
    store: TuningStore;
    instances: readonly InstanceDto[];
    /** Whether the instance installs, repairs, plays or gets mods: it cannot change meanwhile. */
    isBusy: (instanceId: string) => boolean;
    /** Offers to create an instance with Fabric, from an instance that cannot have mods. */
    oncreatewithmods: () => void;
  }

  let { store, instances, isBusy, oncreatewithmods }: Props = $props();

  const instance = $derived(store.instance);
  const state = $derived(store.state);
  const busy = $derived(instance !== null && isBusy(instance.id));
  const isWorking = $derived(store.isApplying || store.undoPhase === 'undoing');
  const canApply = $derived(!busy && !isWorking && store.tickedCount > 0);
  const lastBackup = $derived(store.report?.last_backup ?? null);
</script>

<Section id="my-pc-tuning" title={t('my_pc.tuning.title')} intro={t('my_pc.tuning.intro')}>
  {#if instance === null}
    <p class="muted">{t('my_pc.tuning.no_instance')}</p>
  {:else}
    <InstancePicker id="my-pc-instance" {instances} selectedId={store.instanceId} isLocked={isWorking} onselect={(id) => store.select(id)} />

    {#if state.status === 'failed'}
      <ErrorNotice error={state.error} />
      <button type="button" class="btn retry" onclick={() => void store.retry()}>{t('common.retry')}</button>
    {:else if state.status === 'ready'}
      <div class="table" aria-busy={isWorking}>
        <TuningTable report={state.report} ticks={store.ticks} isLocked={busy || isWorking} ontoggle={(setting) => store.toggle(setting)} />
      </div>

      {#if needsLoader(state.report)}
        <div class="loader">
          <p class="muted">{t('my_pc.tuning.needs_loader')}</p>
          <button type="button" class="btn" onclick={oncreatewithmods}>{t('mods.create_with_mods')}</button>
        </div>
      {/if}

      {#if busy}<p class="busy" role="status">{t('my_pc.tuning.busy')}</p>{/if}
      {#if store.actionError}<ActionError error={store.actionError} onretry={() => void store.retryAction()} />{/if}

      <div class="actions">
        <button type="button" class="btn btn--red btn--big" data-action="apply" disabled={!canApply} onclick={() => void store.apply()}>
          {store.isApplying ? t('my_pc.tuning.applying') : t('my_pc.tuning.apply')}
        </button>
        <button type="button" class="btn" data-action="undo" disabled={busy || isWorking || !store.canUndo} onclick={() => store.askUndo()}>
          {t('my_pc.tuning.undo')}
        </button>
        <p class="muted status" role="status">
          {#if !hasChanges(state.report)}
            {t('my_pc.tuning.all_set')}
          {:else if store.tickedCount === 0}
            {t('my_pc.tuning.tick_something')}
          {:else}
            {t(store.tickedCount === 1 ? 'my_pc.tuning.ticked_one' : 'my_pc.tuning.ticked_other', { count: store.tickedCount })}
          {/if}
          {#if lastBackup}{t('my_pc.tuning.last_copy', { when: backupTime(lastBackup.taken_at, getLocale()) })}{:else}{t('my_pc.tuning.no_copy')}{/if}
        </p>
      </div>

      {#if store.lastOutcome && instance}
        <OutcomeNotice outcome={store.lastOutcome} {instance} oncontinue={() => store.continueWithMods()} />
      {/if}
    {:else}
      <p class="muted" role="status">{t('my_pc.tuning.loading')}</p>
    {/if}
  {/if}
</Section>

<style>
  .retry { justify-self: start; }
  .loader { display: flex; flex-wrap: wrap; align-items: center; gap: 10px 14px; padding: 10px 12px; border-radius: 6px; background: var(--warn-wash); }
  .busy { padding: 8px 10px; border-radius: 6px; background: var(--warn-wash); }
  .actions { display: flex; flex-wrap: wrap; align-items: center; gap: 10px 12px; }
  .status { flex: 1; min-width: 220px; font-size: 14px; }
</style>
