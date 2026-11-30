<script lang="ts">
  import type { OperationProgressEvent } from '../../../lib/api';
  import { formatMegabytes } from '../../../lib/format/format';
  import { currentLocale, t } from '../../../lib/i18n';
  import { progressFraction } from '../play-machine';

  interface Props {
    progress: OperationProgressEvent | null;
    isCancelling: boolean;
    /** Whether the core already gave an operation id, so it can be cancelled. */
    canCancel: boolean;
    oncancel: () => void;
  }

  let { progress, isCancelling, canCancel, oncancel }: Props = $props();

  const stageLabel = $derived(t(`play.stage.${progress?.stage ?? 'downloading_version'}`));
  const fraction = $derived(progressFraction(progress));
  const hasBytes = $derived((progress?.bytes_total ?? 0) > 0);
</script>

<div class="progress">
  <!-- Announced only when the stage changes: the numbers below change ten times a second. -->
  <p class="stage" role="status">{stageLabel}</p>
  <progress
    max="1" value={fraction ?? undefined} aria-label={stageLabel}
  ></progress>
  {#if progress}
    <p class="numbers muted" aria-hidden="true">
      {#if progress.files_total > 0}
        <span>{t('play.files', { done: progress.files_done, total: progress.files_total })}</span>
      {/if}
      {#if hasBytes}
        <span>{formatMegabytes(progress.bytes_done, currentLocale)} / {formatMegabytes(progress.bytes_total, currentLocale)}</span>
      {/if}
    </p>
    {#if progress.current}<p class="current mono muted" aria-hidden="true">{progress.current}</p>{/if}
  {/if}
  <button type="button" class="btn" onclick={oncancel} disabled={!canCancel || isCancelling}>
    {isCancelling ? t('play.cancelling') : t('common.cancel')}
  </button>
</div>

<style>
  .progress { display: grid; gap: 6px; justify-items: stretch; }
  .stage { font-weight: 600; }
  progress { width: 100%; height: 10px; accent-color: var(--poncho); }
  .numbers { display: flex; gap: 14px; font-size: 13px; }
  .current { font-size: 12px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .btn { justify-self: start; }
</style>
