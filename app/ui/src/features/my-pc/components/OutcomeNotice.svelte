<script lang="ts">
  import type { InstanceDto } from '../../../lib/api';
  import { getLocale, t } from '../../../lib/i18n';
  import { backupTime } from '../tuning-logic';
  import type { Outcome } from '../tuning.store.svelte';

  interface Props {
    outcome: Outcome;
    instance: InstanceDto;
    /** Goes on with the mods plan; shown only when the mods row was ticked. */
    oncontinue: () => void;
  }

  let { outcome, instance, oncontinue }: Props = $props();

  const applied = $derived(outcome.kind === 'applied' ? outcome.result : null);
</script>

<div class="outcome" role="status" data-outcome={outcome.kind}>
  {#if applied}
    <p class="head"><b>{t('my_pc.applied.title', { name: instance.name })}</b></p>
    {#if applied.settings.length === 0}
      <p>{t('my_pc.applied.nothing')}</p>
    {:else}
      <ul aria-label={t('my_pc.applied.list_label')}>
        {#each applied.settings as setting (setting)}<li>{t(`tuning.setting.${setting}`)}</li>{/each}
      </ul>
      <p class="muted">{t('my_pc.applied.next_start')} {t('my_pc.applied.can_undo')}</p>
    {/if}
    {#if applied.mod_recipe !== null}
      <p>{t('my_pc.applied.mods_pending')}</p>
      <button type="button" class="btn btn--red" data-action="continue-mods" onclick={oncontinue}>{t('my_pc.applied.continue_mods')}</button>
    {/if}
  {:else if outcome.kind === 'undone'}
    <p class="head"><b>{t('my_pc.undone.title', { name: instance.name })}</b></p>
    <p>{t('my_pc.undone.when', { when: backupTime(outcome.backup.taken_at, getLocale()) })}</p>
  {/if}
</div>

<style>
  .outcome { display: grid; gap: 8px; justify-items: start; padding: 12px 14px; border-radius: 6px; background: var(--ok-wash); border: 1px solid var(--ok); }
  ul { margin: 0; padding-left: 20px; display: grid; gap: 2px; }
</style>
