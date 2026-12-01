<script lang="ts">
  import { t } from '../../../lib/i18n';
  import ErrorNotice from '../../../lib/ui/ErrorNotice.svelte';
  import type { PlayState } from '../play-machine';

  interface Props {
    result: Extract<PlayState, { phase: 'exited' | 'failed' | 'repaired' }>;
    onretry: () => void;
    ondismiss: () => void;
  }

  let { result, onretry, ondismiss }: Props = $props();

  /** Zero is how a game normally ends; anything else is worth looking into. */
  const exitMessage = $derived(
    result.phase === 'repaired' ? t('play.repaired') :
    result.phase !== 'exited' ? '' :
    result.wasClosedByPlayer ? t('play.exit_closed') :
    result.exitCode === null ? t('play.exit_unknown') :
    result.exitCode === 0 ? t('play.exit_ok') :
    t('play.exit_code', { code: result.exitCode }),
  );
  const isAbnormalExit = $derived(result.phase === 'exited' && !result.wasClosedByPlayer && result.exitCode !== 0);
</script>

<div class="result">
  {#if result.phase === 'failed'}
    <ErrorNotice error={result.error} {onretry} />
  {:else}
    <p class={['exit', isAbnormalExit && 'exit--abnormal']} role="status">{exitMessage}</p>
  {/if}
  <button type="button" class="btn dismiss" onclick={ondismiss}>{t('play.dismiss')}</button>
</div>

<style>
  .result { display: grid; gap: 8px; justify-items: start; }
  .exit { padding: 10px 12px; border-radius: 6px; background: var(--ok-wash); width: 100%; }
  .exit--abnormal { background: var(--warn-wash); }
  .dismiss { padding: 4px 10px; font-size: 13px; }
</style>
