<script lang="ts">
  import { t } from '../../../lib/i18n';
  import Dialog from '../../../lib/ui/Dialog.svelte';
  import type { NewInstanceStore } from '../new-instance.store.svelte';
  import StepDetails from './StepDetails.svelte';
  import StepKind from './StepKind.svelte';
  import StepVersion from './StepVersion.svelte';

  let { store }: { store: NewInstanceStore } = $props();

  function submit(event: SubmitEvent): void {
    event.preventDefault();
    void store.advance();
  }
</script>

<Dialog open={store.isOpen} titleId="new-instance-title" onclose={() => store.close()}>
  <form onsubmit={submit}>
    <div class="steps" aria-hidden="true">
      {#each [1, 2, 3] as step (step)}<i class={{ on: step <= store.step }}></i>{/each}
    </div>
    <p class="sr-only" role="status">{t('new_instance.step', { step: store.step, total: 3 })}</p>
    <h2 id="new-instance-title">{t(`new_instance.title_${store.step}`)}</h2>
    <p class="sub muted">{t(`new_instance.subtitle_${store.step}`)}</p>

    {#if store.step === 1}<StepKind />{:else if store.step === 2}<StepVersion {store} />{:else}<StepDetails {store} />{/if}

    <div class="actions">
      {#if store.step === 1}
        <button type="button" class="btn" onclick={() => store.close()}>{t('common.cancel')}</button>
      {:else}
        <button type="button" class="btn" onclick={() => store.back()} disabled={store.isSaving}>{t('common.back')}</button>
      {/if}
      <button type="submit" class="btn btn--red" disabled={!store.canContinue || store.isSaving}>
        {store.step === 3 ? t('new_instance.create') : t('common.next')}
      </button>
    </div>
  </form>
</Dialog>

<style>
  .steps { display: flex; gap: 6px; margin-bottom: 14px; }
  .steps i { flex: 1; height: 6px; border-radius: 2px; background: var(--s2); }
  .steps i.on { background: var(--poncho); }
  .sub { margin-bottom: 16px; }
  .actions { display: flex; justify-content: space-between; gap: 10px; margin-top: 18px; }
</style>
