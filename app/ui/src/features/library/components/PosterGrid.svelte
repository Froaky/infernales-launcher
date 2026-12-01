<script lang="ts">
  import { t } from '../../../lib/i18n';
  import type { InstanceEntryDto } from '../../../lib/api';
  import { entryId } from '../selection';
  import Poster from './Poster.svelte';

  interface Props {
    entries: readonly InstanceEntryDto[];
    selectedId: string | null;
    onselect: (id: string) => void;
    onnew: () => void;
    /** How many mods an instance has, when known. */
    modCount: (id: string) => number | undefined;
  }

  let { entries, selectedId, onselect, onnew, modCount }: Props = $props();
</script>

<ul class="grid">
  {#each entries as entry (entryId(entry))}
    <li><Poster {entry} isSelected={entryId(entry) === selectedId} modCount={modCount(entryId(entry))} {onselect} /></li>
  {/each}
  <li>
    <button type="button" class="new" onclick={onnew}>
      <span><b aria-hidden="true">+</b>{t('library.new_instance')}</span>
    </button>
  </li>
</ul>

<style>
  .grid { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: repeat(auto-fill, minmax(168px, 1fr)); gap: 16px; }
  .new {
    width: 100%; aspect-ratio: 4 / 5; border: 2px dashed var(--line); border-radius: 8px;
    background: none; color: var(--muted); display: grid; place-items: center; text-align: center; cursor: pointer;
  }
  .new:hover { border-color: var(--muted); }
  .new b { font-family: var(--f-display); font-size: 40px; display: block; color: var(--text); line-height: 1; }
  .new span { font-size: 18px; font-weight: 600; }
</style>
