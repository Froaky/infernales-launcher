<script lang="ts">
  import { onMount } from 'svelte';

  import type { InstanceDto } from '../../../lib/api';
  import { t } from '../../../lib/i18n';
  import type { InstalledModsStore } from '../installed-mods.store.svelte';
  import type { InstallTrayStore } from '../install-tray.store.svelte';
  import type { ModSearchStore } from '../mod-search.store.svelte';
  import type { ModsStore, ModsView } from '../mods.store.svelte';
  import InstalledList from './InstalledList.svelte';
  import InstallTray from './InstallTray.svelte';
  import InstancePicker from './InstancePicker.svelte';
  import ModDetail from './ModDetail.svelte';
  import ModSearch from './ModSearch.svelte';
  import NeedsLoader from './NeedsLoader.svelte';
  import RecipeList from './RecipeList.svelte';
  import RemovalDialog from './RemovalDialog.svelte';

  interface Props {
    store: ModsStore;
    search: ModSearchStore;
    tray: InstallTrayStore;
    installed: InstalledModsStore;
    /** The instances of the library that can be read. */
    instances: readonly InstanceDto[];
    /** The one selected in the library, used when the tab opens without an instance. */
    preferredId: string | null;
  }

  let { store, search, tray, installed, instances, preferredId }: Props = $props();

  const VIEWS: readonly ModsView[] = ['recipes', 'search', 'installed'];
  const instance = $derived(store.instance);
  const trayState = $derived(tray.state);
  const chosenRecipe = $derived(trayState.phase === 'ready' && trayState.source.kind === 'recipe' ? trayState.source.recipeId : null);
  const installedCount = $derived(instance ? installed.countOf(instance.id) : undefined);

  onMount(() => void tray.start());

  // The library may learn about an instance a moment after this tab was asked to open on it.
  $effect(() => {
    void instances;
    store.ensureInstance(preferredId);
  });

  function updateAll(): void {
    void tray.updateAll();
  }
</script>

<section class="mods" aria-labelledby="mods-title">
  <div class="main">
    <header class="head">
      <h1 id="mods-title">{t('nav.mods')}</h1>
      <InstancePicker {instances} selectedId={store.instanceId} isLocked={store.isLocked} onselect={(id) => store.selectInstance(id)} />
    </header>

    {#if instance === null}
      <NeedsLoader reason="none" oncreate={() => store.createWithMods()} />
    {:else if store.needsLoader}
      <NeedsLoader reason="vanilla" oncreate={() => store.createWithMods()} />
    {:else}
      <nav class="views" aria-label={t('mods.view_label')}>
        {#each VIEWS as view (view)}
          <button type="button" data-view={view} aria-current={store.view === view ? 'page' : undefined} onclick={() => store.setView(view)}>
            {t(`mods.view.${view}`)}{#if view === 'installed' && installedCount !== undefined}<small>{installedCount}</small>{/if}
          </button>
        {/each}
      </nav>

      {#if store.view === 'recipes'}
        <RecipeList recipes={store.recipes} chosenId={chosenRecipe} onchoose={(id) => tray.chooseRecipe(id)} onretry={() => store.loadRecipes()} />
      {:else if store.view === 'search'}
        {#if search.detail}
          <ModDetail detail={search.detail} {search} {tray} />
        {:else}
          <ModSearch {instance} {search} {tray} />
        {/if}
      {:else}
        <InstalledList store={installed} isLocked={store.isLocked} onupdateall={updateAll} />
      {/if}
    {/if}
  </div>
  {#if instance !== null && !store.needsLoader}<InstallTray store={tray} />{/if}
</section>
<RemovalDialog store={installed} />

<style>
  .mods { height: 100%; display: grid; grid-template-columns: 1fr 340px; overflow: hidden; }
  .main { overflow: auto; padding: 24px 28px 28px; display: grid; gap: 14px; align-content: start; grid-auto-rows: max-content; min-width: 0; }
  .head { display: flex; align-items: flex-end; justify-content: space-between; gap: 16px; flex-wrap: wrap; }
  h1 { font-size: 44px; line-height: 1; }
  .views { display: flex; gap: 4px; border-bottom: 1px solid var(--line); }
  .views button {
    display: flex; align-items: center; gap: 6px; padding: 8px 14px; border: 0; background: none; color: var(--muted);
    font-weight: 600; border-bottom: 3px solid transparent; cursor: pointer;
  }
  .views button[aria-current='page'] { color: var(--text); border-bottom-color: var(--poncho); }
  .views small { padding: 1px 6px; border-radius: 3px; background: var(--s2); font-size: 12px; }
</style>
