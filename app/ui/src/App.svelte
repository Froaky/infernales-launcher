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
    account, deleteInstance, gameConsole, instanceActions, instanceSettings, library, newInstance, play, settings,
  } from './composition';
  import type { InstanceEntryDto } from './lib/api';
  import { t } from './lib/i18n';
  import AppHeader, { type Tab } from './lib/ui/AppHeader.svelte';
  import StatusBar from './lib/ui/StatusBar.svelte';

  let section = $state<Tab>('library');
  // The settings screen is its own chunk: it is loaded the first time the tab opens.
  let hasOpenedSettings = $state(false);

  function select(tab: Tab): void {
    section = tab;
    if (tab === 'settings') hasOpenedSettings = true;
  }

  onMount(() => {
    void account.load();
    void play.start();
    void gameConsole.start();
  });

  function requestDelete(entry: InstanceEntryDto): void {
    const label = entry.status === 'ok' ? entry.instance.name : `${t('library.broken_title')} (${entry.id})`;
    deleteInstance.request({ id: entryId(entry), label });
  }

  function deleteBlockedReason(id: string): string | null {
    return play.isBusy(id) ? t('library.delete_blocked') : null;
  }
</script>

<div class="window">
  <AppHeader active={section} onselect={select}>
    {#snippet trailing()}<AccountChip store={account} />{/snippet}
  </AppHeader>
  <main>
    <!-- Both screens stay mounted once opened, so going back finds everything as it was. -->
    <div class="view" hidden={section !== 'library'}>
      <LibraryView store={library} onnew={() => newInstance.open()} ondelete={requestDelete} {deleteBlockedReason}>
        {#snippet playPanel(instance)}
          <PlayPanel instanceId={instance.id} store={play} {gameConsole} />
        {/snippet}
        {#snippet manage(instance)}
          <InstanceActions {instance} store={instanceActions} isBusy={play.isBusy(instance.id)} />
          <InstanceSettings {instance} store={instanceSettings} isLocked={play.isBusy(instance.id)} />
        {/snippet}
      </LibraryView>
    </div>
    {#if hasOpenedSettings}
      <div class="view" hidden={section !== 'settings'}>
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
