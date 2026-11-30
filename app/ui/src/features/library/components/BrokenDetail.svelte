<script lang="ts">
  import type { UiError } from '../../../lib/api';
  import { t } from '../../../lib/i18n';
  import ErrorNotice from '../../../lib/ui/ErrorNotice.svelte';

  interface Props {
    id: string;
    error: UiError;
    ondelete: () => void;
  }

  let { id, error, ondelete }: Props = $props();
</script>

<aside class="detail" aria-label={t('library.detail_label')}>
  <h2>{t('library.broken_title')}</h2>
  <p class="mono muted">{id}</p>
  <ErrorNotice {error} />
  <p class="hint">{t('library.broken_explanation')}</p>
  <button type="button" class="btn btn--danger" onclick={ondelete}>{t('library.delete')}</button>
</aside>

<style>
  .detail { border-left: 1px solid var(--line); background: var(--s1); padding: 22px; display: grid; gap: 14px; align-content: start; justify-items: start; }
  h2 { font-size: 44px; line-height: 0.95; }
  @media (max-width: 1100px) { .detail { border-left: 0; border-top: 1px solid var(--line); } }
</style>
