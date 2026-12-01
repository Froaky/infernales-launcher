<script lang="ts">
  import { getLocale, t } from '../../../lib/i18n';
  import { formatCount, formatSize } from '../../../lib/format/format';
  import ErrorNotice from '../../../lib/ui/ErrorNotice.svelte';
  import type { InstallTrayStore } from '../install-tray.store.svelte';
  import type { DetailState, ModSearchStore } from '../mod-search.store.svelte';
  import ModIcon from './ModIcon.svelte';

  interface Props {
    detail: DetailState;
    search: ModSearchStore;
    tray: InstallTrayStore;
  }

  let { detail, search, tray }: Props = $props();

  const project = $derived(detail.project);
  const state = $derived(detail.detail);
  const isPicked = $derived(tray.isPicked([project.id, project.slug]));
</script>

<button type="button" class="btn back" onclick={() => search.closeDetail()}>← {t('mods.detail.back')}</button>

<article class="detail" aria-labelledby="mod-detail-title">
  <header>
    <ModIcon {project} store={search} size={64} />
    <div>
      <h2 id="mod-detail-title">{project.title}</h2>
      <p class="muted">{t('mods.row.downloads', { count: formatCount(project.downloads, getLocale()) })}</p>
    </div>
    <button type="button" class={['btn', isPicked ? '' : 'btn--red']} onclick={() => (isPicked ? tray.removePick([project.id, project.slug]) : tray.addPick(project.id))}>
      {isPicked ? t('mods.row.added') : t('mods.row.add')}
    </button>
  </header>

  <p class="description">{project.description}</p>

  {#if state.status === 'loading'}
    <p class="muted" role="status">{t('mods.detail.loading')}</p>
  {:else if state.status === 'failed'}
    <ErrorNotice error={state.error} />
  {:else}
    <dl>
      <div>
        <dt>{t('mods.detail.version')}</dt>
        <dd>
          {#if state.value.version}
            {t('mods.detail.version_value', {
              number: state.value.version.number,
              channel: t(`mods.channel.${state.value.version.channel}`),
              size: formatSize(state.value.version.size, getLocale()),
            })}
          {:else}
            <span class="chip chip--warn">{t('mods.detail.unavailable')}</span>
          {/if}
        </dd>
      </div>
      {#if state.value.installed}
        <div><dt>{t('mods.detail.installed')}</dt><dd>{t('mods.detail.installed_as', { number: state.value.installed.version_number })}</dd></div>
      {/if}
      <div>
        <dt>{t('mods.detail.needs')}</dt>
        <dd>
          {#if detail.needs === null}
            <span class="muted">{t('mods.detail.needs_unknown')}</span>
          {:else if detail.needs.length === 0}
            {t('mods.detail.needs_none')}
          {:else}
            {detail.needs.map((mod) => mod.title).join(', ')}
          {/if}
        </dd>
      </div>
    </dl>
  {/if}
</article>

<style>
  .back { margin-bottom: 14px; }
  .detail { display: grid; gap: 14px; padding: 18px; background: var(--s1); border: 1px solid var(--line); border-radius: 10px; }
  header { display: grid; grid-template-columns: auto 1fr auto; gap: 14px; align-items: center; }
  h2 { font-size: 40px; line-height: 1; }
  .description { font-size: 15px; }
  dl { margin: 0; display: grid; gap: 10px; }
  dl > div { display: grid; grid-template-columns: 180px 1fr; gap: 10px; padding-top: 10px; border-top: 1px solid var(--line); }
  dt { color: var(--muted); font-size: 13.5px; font-weight: 600; }
  dd { margin: 0; }
</style>
