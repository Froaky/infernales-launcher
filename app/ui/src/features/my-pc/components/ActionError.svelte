<script lang="ts">
  import { t } from '../../../lib/i18n';
  import { errorMessage, type TranslatableError } from '../../../lib/i18n/error-message';

  interface Props {
    error: TranslatableError;
    onretry: () => void;
  }

  let { error, onretry }: Props = $props();
</script>

<!-- Always offers a retry: a busy instance (installing or playing) is the usual reason, and it passes. -->
<div class="notice" role="alert" data-error={error.code}>
  <p>{errorMessage(error)}</p>
  <button type="button" class="btn" onclick={onretry}>{t('common.retry')}</button>
</div>

<style>
  .notice {
    display: grid; gap: 10px; justify-items: start; padding: 12px 14px;
    border: 1px solid var(--poncho-hi); border-radius: 6px; background: var(--bad-wash);
  }
</style>
