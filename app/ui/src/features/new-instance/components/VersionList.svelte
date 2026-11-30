<script lang="ts">
  import type { VersionDto } from '../../../lib/api';
  import { t } from '../../../lib/i18n';
  import {
    isNavigationKey,
    moveSelection,
    scrollTopToReveal,
    visibleWindow,
  } from '../version-list';

  interface Props {
    versions: readonly VersionDto[];
    selectedId: string | null;
    onselect: (id: string) => void;
  }

  let { versions, selectedId, onselect }: Props = $props();

  const ROW_HEIGHT = 44;
  const VIEWPORT_HEIGHT = 264;
  const PAGE_ROWS = Math.floor(VIEWPORT_HEIGHT / ROW_HEIGHT);

  let box = $state<HTMLDivElement>();
  let scrollTop = $state(0);

  // Only the rows in view are drawn: the list can have hundreds of versions.
  const range = $derived(visibleWindow(scrollTop, VIEWPORT_HEIGHT, ROW_HEIGHT, versions.length));
  const shown = $derived(versions.slice(range.start, range.end));
  const selectedIndex = $derived(versions.findIndex((version) => version.id === selectedId));

  function onkeydown(event: KeyboardEvent): void {
    if (!isNavigationKey(event.key)) return;
    event.preventDefault();
    const index = moveSelection(selectedIndex, versions.length, event.key, PAGE_ROWS);
    const version = versions[index];
    if (!version || !box) return;
    onselect(version.id);
    box.scrollTop = scrollTopToReveal(index, box.scrollTop, VIEWPORT_HEIGHT, ROW_HEIGHT);
  }
</script>

<div
  class="box" bind:this={box} role="listbox" tabindex="0" aria-label={t('new_instance.versions_label')}
  aria-activedescendant={selectedId ? `version-${selectedId}` : undefined}
  onscroll={() => (scrollTop = box?.scrollTop ?? 0)} {onkeydown}
>
  <div class="space" style:height={`${versions.length * ROW_HEIGHT}px`}>
    {#each shown as version, offset (version.id)}
      {@const index = range.start + offset}
      <!-- Keyboard use goes through the listbox itself (arrows), so the options are not tab stops. -->
      <div
        class="row" id={`version-${version.id}`} role="option" tabindex="-1"
        aria-selected={version.id === selectedId} aria-setsize={versions.length} aria-posinset={index + 1}
        style:top={`${index * ROW_HEIGHT}px`} onclick={() => onselect(version.id)}
        onkeydown={(event) => event.key === 'Enter' && onselect(version.id)}
      >
        <b>{version.id}</b>
        <span class="chip">{t(`versions.kind.${version.kind}`)}</span>
      </div>
    {/each}
  </div>
</div>

<style>
  .box { height: 264px; overflow: auto; border: 1px solid var(--line); border-radius: 6px; background: var(--bg); }
  .space { position: relative; }
  .row {
    position: absolute; left: 0; right: 0; height: 44px; display: flex; align-items: center; gap: 10px;
    padding: 0 12px; border-top: 1px solid var(--line); cursor: pointer;
  }
  .row:hover { background: var(--s2); }
  .row[aria-selected='true'] { background: var(--s2); box-shadow: inset 3px 0 0 var(--poncho); }
  b { font-family: var(--f-display); font-weight: 800; font-size: 22px; flex: 1; }
</style>
