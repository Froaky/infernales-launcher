<script lang="ts">
  import type { ModProjectDto } from '../../../lib/api';
  import { getLocale, t } from '../../../lib/i18n';
  import { formatCount } from '../../../lib/format/format';
  import type { ModSearchStore } from '../mod-search.store.svelte';
  import ModIcon from './ModIcon.svelte';

  interface Props {
    project: ModProjectDto;
    search: ModSearchStore;
    isInstalled: boolean;
    isPicked: boolean;
    onopen: () => void;
    onadd: () => void;
    onremove: () => void;
  }

  let { project, search, isInstalled, isPicked, onopen, onadd, onremove }: Props = $props();
</script>

<li class="row" data-mod={project.slug}>
  <ModIcon {project} store={search} />
  <div class="text">
    <button type="button" class="title" onclick={onopen} aria-label={t('mods.row.details', { name: project.title })}>{project.title}</button>
    <p class="muted">{project.description}</p>
    <p class="meta muted">{t('mods.row.downloads', { count: formatCount(project.downloads, getLocale()) })}</p>
  </div>
  <div class="side">
    {#if isInstalled}<span class="chip chip--ok">{t('mods.row.installed')}</span>{/if}
    {#if isPicked}
      <button type="button" class="btn" onclick={onremove} aria-label={t('mods.row.remove_pick', { name: project.title })}>{t('mods.row.added')}</button>
    {:else}
      <button type="button" class="btn btn--red" data-action="add" onclick={onadd} aria-label={t('mods.row.add_label', { name: project.title })}>{t('mods.row.add')}</button>
    {/if}
  </div>
</li>

<style>
  .row { display: grid; grid-template-columns: 46px 1fr auto; gap: 14px; align-items: center; padding: 12px 16px; border-top: 1px solid var(--line); }
  .row:first-child { border-top: 0; }
  .title {
    border: 0; padding: 0; background: none; cursor: pointer; text-align: left; font-family: var(--f-display);
    font-weight: 800; font-size: 24px; line-height: 1; color: var(--text);
  }
  .title:hover { color: var(--poncho-hi); text-decoration: underline; }
  p { font-size: 13.5px; margin-top: 3px; }
  .text { min-width: 0; }
  .text p:first-of-type { display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
  .meta { font-size: 12.5px; }
  .side { display: grid; gap: 6px; justify-items: end; }
</style>
