<script lang="ts">
  import VersionsView from './features/versions/components/VersionsView.svelte';
  import AppHeader from './lib/ui/AppHeader.svelte';
</script>

<div class="window">
  <AppHeader />
  <main><VersionsView /></main>
</div>

<style>
  .window { display: flex; flex-direction: column; height: 100%; }
  main { flex: 1; min-height: 0; }
</style>
