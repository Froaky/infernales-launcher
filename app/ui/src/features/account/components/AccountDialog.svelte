<script lang="ts">
  import { t } from '../../../lib/i18n';
  import { errorMessage } from '../../../lib/i18n/error-message';
  import Dialog from '../../../lib/ui/Dialog.svelte';
  import type { AccountStore } from '../account.store.svelte';
  import AccountForm from './AccountForm.svelte';

  let { store }: { store: AccountStore } = $props();
</script>

<Dialog open={store.isDialogOpen} titleId="account-title" onclose={() => store.closeDialog()}>
  <h2 id="account-title">{t('account.title')}</h2>
  <div class="tabs" role="tablist" aria-label={t('account.tabs')}>
    <button type="button" role="tab" id="tab-offline" aria-selected="true" aria-controls="panel-offline">
      {t('account.tab_offline')}
    </button>
    <button type="button" role="tab" aria-selected="false" disabled>
      {t('account.tab_microsoft')} <small class="soon">{t('common.soon')}</small>
    </button>
  </div>
  {#if store.loadError}<p class="hint hint--bad">{errorMessage(store.loadError)}</p>{/if}
  <AccountForm {store} />
</Dialog>

<style>
  .tabs { display: flex; margin: 8px 0 16px; border-bottom: 1px solid var(--line); }
  .tabs button {
    display: flex; gap: 6px; align-items: center; padding: 10px 14px; border: 0; background: none;
    color: var(--muted); font-weight: 600; border-bottom: 3px solid transparent;
  }
  .tabs button[aria-selected='true'] { color: var(--text); border-bottom-color: var(--poncho); }
  .tabs button:disabled { cursor: default; }
  .soon { font-size: 11px; padding: 1px 6px; border-radius: 3px; background: var(--s2); }
</style>
