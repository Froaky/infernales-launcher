<script lang="ts">
  import { onMount } from 'svelte';

  import AccountChip from './features/account/components/AccountChip.svelte';
  import AccountDialog from './features/account/components/AccountDialog.svelte';
  import DeleteInstanceDialog from './features/delete-instance/components/DeleteInstanceDialog.svelte';
  import LibraryView from './features/library/components/LibraryView.svelte';
  import NewInstanceDialog from './features/new-instance/components/NewInstanceDialog.svelte';
  import { entryId } from './features/library/selection';
  import PlayPanel from './features/play/components/PlayPanel.svelte';
  import { account, deleteInstance, gameConsole, library, newInstance, play } from './composition';
  import type { InstanceEntryDto } from './lib/api';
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

  function deleteBlockedReason(id: string): string | null {
    return play.isBusy(id) ? t('library.delete_blocked') : null;
  }
</script>

<div class="window">
  <AppHeader>
    {#snippet trailing()}<AccountChip store={account} />{/snippet}
  </AppHeader>
  <main>
    <LibraryView store={library} onnew={() => newInstance.open()} ondelete={requestDelete} {deleteBlockedReason}>
      {#snippet playPanel(instance)}
        <PlayPanel instanceId={instance.id} store={play} {gameConsole} />
      {/snippet}
    </LibraryView>
  </main>
  <StatusBar />
</div>
<AccountDialog store={account} />
<DeleteInstanceDialog store={deleteInstance} />
<NewInstanceDialog store={newInstance} />

<style>
  /* The window cannot be narrower than this; the detail panel moves below before that. */
  .window { display: flex; flex-direction: column; height: 100%; min-width: 960px; }
  main { flex: 1; min-height: 0; }
</style>
