<script lang="ts">
  import { errorMessage, isRetryable, type TranslatableError } from '../i18n/error-message';
  import { t } from '../i18n';

  interface Props {
    error: TranslatableError;
    /** When given and the error can go away by trying again, a retry button appears. */
    onretry?: () => void;
  }

  let { error, onretry }: Props = $props();
</script>

<div class="notice" role="alert">
  <p>{errorMessage(error)}</p>
  {#if onretry && isRetryable(error)}
    <button type="button" class="btn" onclick={onretry}>{t('common.retry')}</button>
  {/if}
</div>

<style>
  .notice {
    display: grid; gap: 10px; justify-items: start; padding: 12px 14px;
    border: 1px solid var(--poncho-hi); border-radius: 6px; background: var(--bad-wash);
  }
</style>
