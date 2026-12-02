<script lang="ts">
  import type { Snippet } from 'svelte';
  import { onMount } from 'svelte';

  import type { InstanceDto, InstanceEntryDto } from '../../../lib/api';
  import { t } from '../../../lib/i18n';
  import ErrorNotice from '../../../lib/ui/ErrorNotice.svelte';
  import type { LibraryStore } from '../library.store.svelte';
  import BrokenDetail from './BrokenDetail.svelte';
  import EmptyLibrary from './EmptyLibrary.svelte';
  import InstanceDetail from './InstanceDetail.svelte';
  import PosterGrid from './PosterGrid.svelte';

  interface Props {
    store: LibraryStore;
    onnew: () => void;
    /** The play controls of an instance, drawn by the play feature. */
    playPanel: Snippet<[InstanceDto]>;
    /** The actions and settings of an instance, drawn by their own features. */
    manage: Snippet<[InstanceDto]>;
    ondelete: (entry: InstanceEntryDto) => void;
    /** Why an instance cannot be deleted right now, or `null`. */
    deleteBlockedReason: (id: string) => string | null;
    /** How many mods an instance has, when known. */
    modCount: (id: string) => number | undefined;
    /** Opens the Mods tab on an instance. */
    onopenmods: (instance: InstanceDto) => void;
    onopenmypc: (instance: InstanceDto) => void;
  }

  let { store, onnew, playPanel, manage, ondelete, deleteBlockedReason, modCount, onopenmods, onopenmypc }: Props = $props();

  onMount(() => store.load());

  const selected = $derived(store.selected);
  const listState = $derived(store.state);
</script>

<section class={['library', listState.status === 'ready' && store.entries.length > 0 && 'with-detail']} aria-labelledby="library-title" aria-busy={listState.status === 'loading'}>
  <div class="list">
    <header class="head">
      <h1 id="library-title">{t('library.title')}</h1>
      {#if listState.status === 'ready'}
        <span class="muted">{t(listState.entries.length === 1 ? 'library.count_one' : 'library.count_other', { count: listState.entries.length })}</span>
      {/if}
    </header>

    {#if listState.status === 'loading'}
      <ul class="skeleton" aria-hidden="true">{#each [1, 2, 3, 4] as slot (slot)}<li></li>{/each}</ul>
      <p class="sr-only" role="status">{t('library.loading')}</p>
    {:else if listState.status === 'failed'}
      <ErrorNotice error={listState.error} onretry={() => store.load()} />
    {:else if listState.entries.length === 0}
      <EmptyLibrary {onnew} />
    {:else}
      <PosterGrid entries={listState.entries} selectedId={store.selectedId} onselect={(id) => store.select(id)} {onnew} {modCount} />
    {/if}
  </div>

  {#if selected?.status === 'ok'}
    {@const instance = selected.instance}
    {#snippet instancePlayPanel()}{@render playPanel(instance)}{/snippet}
    {#snippet instanceManage()}{@render manage(instance)}{/snippet}
    <InstanceDetail
      {instance} playPanel={instancePlayPanel} manage={instanceManage} deleteBlockedReason={deleteBlockedReason(instance.id)}
      modCount={modCount(instance.id)} onopenmods={() => onopenmods(instance)} onopenmypc={() => onopenmypc(instance)} ondelete={() => ondelete(selected)}
    />
  {:else if selected?.status === 'broken'}
    <BrokenDetail id={selected.id} error={selected.error} ondelete={() => ondelete(selected)} />
  {/if}
</section>

<style>
  .library { height: 100%; display: grid; grid-template-columns: 1fr; overflow: auto; }
  .library.with-detail { grid-template-columns: 1fr 372px; overflow: hidden; }
  .list { overflow: auto; padding: 24px 28px 28px; display: grid; gap: 16px; align-content: start; }
  .head { display: flex; align-items: flex-end; justify-content: space-between; }
  h1 { font-size: 44px; line-height: 1; }
  .skeleton { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: repeat(auto-fill, minmax(168px, 1fr)); gap: 16px; }
  .skeleton li { aspect-ratio: 4 / 5; border-radius: 8px; background: var(--s1); border: 1px solid var(--line); }
  @media (max-width: 1100px) {
    .library.with-detail { grid-template-columns: 1fr; grid-auto-rows: max-content; overflow: auto; }
    .list { overflow: visible; }
  }
</style>
