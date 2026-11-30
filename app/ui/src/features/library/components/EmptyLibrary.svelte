<script lang="ts">
  import { t } from '../../../lib/i18n';

  let { onnew }: { onnew: () => void } = $props();
</script>

<div class="empty">
  <h2>{t('library.empty_title')}</h2>
  <p class="muted">{t('library.empty_text')}</p>
  <button type="button" class="btn btn--red btn--big" onclick={onnew}>{t('library.empty_action')}</button>
</div>

<style>
  .empty {
    display: grid; gap: 12px; justify-items: start; padding: 40px; border: 2px dashed var(--line);
    border-radius: 8px; max-width: 560px;
  }
  h2 { font-size: 40px; line-height: 1; }
</style>
