<script lang="ts">
  import { onMount } from 'svelte';

  import { t } from '../../../lib/i18n';
  import { createVersionsStore } from '../versions.store.svelte';

  const store = createVersionsStore();

  onMount(() => store.load());
</script>

<section class="versions" aria-labelledby="versions-title" aria-busy={store.state.status === 'loading'}>
  <header class="head">
    <h1 id="versions-title">{t('versions.title')}</h1>
    {#if store.state.status === 'ready'}
      <span class="muted">{t('versions.count', { count: store.state.versions.length })}</span>
    {/if}
  </header>

  {#if store.state.status === 'loading'}
    <p class="muted" role="status">{t('versions.loading')}</p>
  {:else if store.state.status === 'failed'}
    <div class="error" role="alert">
      <p>{t(store.state.error.code, store.state.error.params)}</p>
      <button type="button" onclick={() => store.load()}>{t('versions.retry')}</button>
    </div>
  {:else if store.state.versions.length === 0}
    <p class="muted">{t('versions.empty')}</p>
  {:else}
    <ul class="list">
      {#each store.state.versions as version (version.id)}
        <li class="row">
          <span class="mono">{version.id}</span>
          <span class="muted">{t(`versions.kind.${version.kind}`)}</span>
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  .versions { padding: 22px; height: 100%; overflow-y: auto; }
  .head { display: flex; align-items: baseline; justify-content: space-between; margin-bottom: 16px; }
  h1 { font-size: 34px; }
  .list { list-style: none; margin: 0; padding: 0; display: grid; gap: 6px; max-width: 640px; }
  .row {
    display: flex; justify-content: space-between; align-items: center;
    padding: 10px 14px; background: var(--s1); border: 1px solid var(--line); border-radius: 6px;
    /* Skips layout and paint of rows that are off screen: the cheap alternative to virtualising. */
    content-visibility: auto; contain-intrinsic-size: auto 44px;
  }
  .error { display: grid; gap: 12px; justify-items: start; max-width: 640px; padding: 14px; border: 1px solid var(--poncho); border-radius: 6px; background: var(--s1); }
  button { background: var(--poncho); border: 0; border-radius: 6px; padding: 8px 16px; font-weight: 600; cursor: pointer; }
  button:hover { background: var(--poncho-hi); }
</style>
