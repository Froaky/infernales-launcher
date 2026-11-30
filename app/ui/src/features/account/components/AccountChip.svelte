<script lang="ts">
  import { t } from '../../../lib/i18n';
  import type { AccountStore } from '../account.store.svelte';

  let { store }: { store: AccountStore } = $props();

  const initial = $derived(store.account ? [...store.account.name][0]?.toUpperCase() : '?');
</script>

<button type="button" class="chip-account" aria-label={t('account.change')} onclick={() => store.openDialog()}>
  <span class="avatar" aria-hidden="true">{initial}</span>
  <span>
    <b>{store.account?.name ?? t('account.none')}</b>
    <small>{t('account.kind_offline')}</small>
  </span>
</button>

<style>
  .chip-account {
    display: flex; align-items: center; gap: 10px; white-space: nowrap; border: 1px solid var(--line);
    background: var(--bg); border-radius: 6px; padding: 6px 12px 6px 6px; text-align: left; cursor: pointer;
  }
  .chip-account:hover { border-color: var(--muted); }
  .avatar {
    width: 30px; height: 30px; border-radius: 4px; background: var(--poncho); display: grid;
    place-items: center; font-family: var(--f-display); font-weight: 900; font-size: 19px; color: var(--lana);
  }
  small { display: block; color: var(--muted); font-size: 12px; line-height: 1.1; }
</style>
