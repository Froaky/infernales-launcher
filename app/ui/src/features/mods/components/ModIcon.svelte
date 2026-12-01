<script lang="ts">
  import { onMount } from 'svelte';

  import type { ModProjectDto } from '../../../lib/api';
  import type { ModSearchStore } from '../mod-search.store.svelte';

  interface Props {
    project: ModProjectDto;
    store: ModSearchStore;
    /** Side of the square, in pixels. */
    size?: number;
  }

  let { project, store, size = 46 }: Props = $props();

  // The icon is asked for when the row appears, and only if the mod has one.
  onMount(() => {
    if (project.has_icon) store.requestIcon(project.id);
  });

  const icon = $derived(store.iconOf(project.id));
  const letter = $derived([...project.title.replace(/[^\p{L}\p{N}]/gu, '')][0]?.toUpperCase() ?? '?');
</script>

<span class="tile" style:width={`${size}px`} style:height={`${size}px`} aria-hidden="true">
  {#if icon?.status === 'ready'}
    <img src={icon.src} alt="" width={size} height={size} />
  {:else}
    <span class={['letter', icon?.status === 'loading' && 'letter--loading']}>{letter}</span>
  {/if}
</span>

<style>
  .tile { flex: none; display: grid; place-items: center; border-radius: 6px; overflow: hidden; background: var(--s2); }
  img { display: block; object-fit: cover; }
  .letter { font-family: var(--f-display); font-weight: 900; font-size: 25px; color: var(--muted); }
  .letter--loading { opacity: 0.5; }
</style>
