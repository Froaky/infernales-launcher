<script lang="ts">
  import { onMount } from 'svelte';

  import AccountChip from './features/account/components/AccountChip.svelte';
  import AccountDialog from './features/account/components/AccountDialog.svelte';
  import ActionDialogs from './features/instance-actions/components/ActionDialogs.svelte';
  import InstanceActions from './features/instance-actions/components/InstanceActions.svelte';
  import InstanceSettings from './features/instance-settings/components/InstanceSettings.svelte';
  import DeleteInstanceDialog from './features/delete-instance/components/DeleteInstanceDialog.svelte';
  import LibraryView from './features/library/components/LibraryView.svelte';
  import NewInstanceDialog from './features/new-instance/components/NewInstanceDialog.svelte';
  import { entryId } from './features/library/selection';
  import PlayPanel from './features/play/components/PlayPanel.svelte';
  import {
    account, deleteInstance, gameConsole, hardware, installedMods, instanceActions, instanceSettings, library, modSearch, modTray, mods,
    navigation, newInstance, play, settings, tuning,
  } from './composition';
  import type { InstanceDto, InstanceEntryDto } from './lib/api';
  import { t } from './lib/i18n';
  import AppHeader from './lib/ui/AppHeader.svelte';
  import StatusBar from './lib/ui/StatusBar.svelte';


  onMount(() => {
    void account.load();
    void play.start();
    void gameConsole.start();
  });

  function requestDelete(entry: InstanceEntryDto): void {
    const label = entry.status === 'ok' ? entry.instance.name : `${t('library.broken_title')} (${entry.id})`;
    deleteInstance.request({ id: entryId(entry), label });
  }

  /** Whether the game or the mods are busy in an instance: it cannot be deleted, changed or played. */
  function isBusy(id: string): boolean {
    return play.isBusy(id) || modTray.isBusy(id);
  }

  function deleteBlockedReason(id: string): string | null {
    return isBusy(id) ? t('library.delete_blocked') : null;
  }

  function openMods(instance: InstanceDto): void {
    mods.openFor(instance.id, instance.loader === 'vanilla' ? 'recipes' : 'installed');
    navigation.go('mods');
  }

  function openMyPc(instance: InstanceDto): void {
    tuning.openFor(instance.id);
    navigation.go('my_pc');
  }

  // How many mods each instance with a loader has, for its card and its panel.
  $effect(() => {
    const withLoader = library.instances.filter((instance) => instance.loader !== 'vanilla').map((instance) => instance.id);
    if (withLoader.length > 0) void installedMods.loadCounts(withLoader);
  });
</script>

<div class="window">
  <AppHeader active={navigation.section} onselect={(tab) => navigation.go(tab)}>
    {#snippet trailing()}<AccountChip store={account} />{/snippet}
  </AppHeader>
  <main>
    <!-- Both screens stay mounted once opened, so going back finds everything as it was. -->
    <div class="view" hidden={navigation.section !== 'library'}>
      <LibraryView
        store={library} onnew={() => newInstance.open()} ondelete={requestDelete} {deleteBlockedReason}
        modCount={(id) => installedMods.countOf(id)} onopenmods={openMods} onopenmypc={openMyPc}
      >
        {#snippet playPanel(instance)}
          <PlayPanel instanceId={instance.id} store={play} {gameConsole} isBlocked={modTray.isBusy(instance.id)} />
        {/snippet}
        {#snippet manage(instance)}
          <InstanceActions {instance} store={instanceActions} isBusy={isBusy(instance.id)} />
          <InstanceSettings {instance} store={instanceSettings} isLocked={isBusy(instance.id)} />
        {/snippet}
      </LibraryView>
    </div>
    <!-- The mods screen is its own chunk too: it is loaded the first time the tab opens. -->
    {#if navigation.hasOpened('mods')}
      <div class="view" hidden={navigation.section !== 'mods'}>
        {#await import('./features/mods/components/ModsView.svelte') then module}
          <module.default
            store={mods} search={modSearch} tray={modTray} installed={installedMods}
            instances={library.instances} preferredId={library.selectedId}
          />
        {/await}
      </div>
    {/if}
    <!-- Mi PC is its own chunk as well; the computer is only read once it is shown. -->
    {#if navigation.hasOpened('my_pc')}
      <div class="view" hidden={navigation.section !== 'my_pc'}>
        {#await import('./features/my-pc/components/MyPcView.svelte') then module}
          <module.default
            {hardware} {tuning} instances={library.instances} preferredId={library.selectedId}
            isVisible={navigation.section === 'my_pc'} {isBusy} oncreatewithmods={() => mods.createWithMods()}
          />
        {/await}
      </div>
    {/if}
    {#if navigation.hasOpened('settings')}
      <div class="view" hidden={navigation.section !== 'settings'}>
        {#await import('./features/settings/components/SettingsView.svelte') then module}
          <module.default store={settings} />
        {/await}
      </div>
    {/if}
  </main>
  <StatusBar />
</div>
<AccountDialog store={account} />
<DeleteInstanceDialog store={deleteInstance} />
<NewInstanceDialog store={newInstance} />
<ActionDialogs store={instanceActions} />

<style>
  /* The window cannot be narrower than this; the detail panel moves below before that. */
  .window { display: flex; flex-direction: column; height: 100%; min-width: 960px; }
  main { flex: 1; min-height: 0; }
  .view { height: 100%; }
</style>
