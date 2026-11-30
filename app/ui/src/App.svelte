<script lang="ts">
  import { onMount } from 'svelte';

  import AccountChip from './features/account/components/AccountChip.svelte';
  import AccountDialog from './features/account/components/AccountDialog.svelte';
  import VersionsView from './features/versions/components/VersionsView.svelte';
  import { account } from './composition';
  import AppHeader from './lib/ui/AppHeader.svelte';
  import StatusBar from './lib/ui/StatusBar.svelte';

  onMount(() => account.load());
</script>

<div class="window">
  <AppHeader>
    {#snippet trailing()}<AccountChip store={account} />{/snippet}
  </AppHeader>
  <main><VersionsView /></main>
  <StatusBar />
</div>
<AccountDialog store={account} />

<style>
  /* The window cannot be narrower than this; the detail panel moves below before that. */
  .window { display: flex; flex-direction: column; height: 100%; min-width: 960px; }
  main { flex: 1; min-height: 0; }
</style>
