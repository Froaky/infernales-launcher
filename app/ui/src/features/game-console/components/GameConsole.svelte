<script lang="ts">
  import { onDestroy, onMount } from 'svelte';

  import { t } from '../../../lib/i18n';
  import type { GameConsoleStore } from '../game-console.store.svelte';
  import { isScrolledToEnd, linesToText } from '../game-log';

  let { store, instanceId }: { store: GameConsoleStore; instanceId: string } = $props();

  const COPIED_NOTICE_MS = 2000;

  let viewport = $state<HTMLDivElement>();
  let isFollowing = $state(true);
  let hasCopied = $state(false);
  let copiedTimer: ReturnType<typeof setTimeout> | undefined;
  const lines = $derived(store.linesOf(instanceId));

  onMount(() => store.restore(instanceId));
  onDestroy(() => clearTimeout(copiedTimer));

  // Follows the end of the output until the player scrolls up; "Follow" brings it back.
  $effect(() => {
    void lines;
    if (isFollowing && viewport) viewport.scrollTop = viewport.scrollHeight;
  });

  function onscroll(): void {
    if (viewport) isFollowing = isScrolledToEnd(viewport);
  }

  async function copy(): Promise<void> {
    await navigator.clipboard.writeText(linesToText(lines));
    hasCopied = true;
    clearTimeout(copiedTimer);
    copiedTimer = setTimeout(() => (hasCopied = false), COPIED_NOTICE_MS);
  }
</script>

<div class="console">
  <div class="tools">
    {#if !isFollowing}
      <button type="button" class="btn" onclick={() => (isFollowing = true)}>{t('console.follow')}</button>
    {/if}
    <button type="button" class="btn" onclick={copy} disabled={lines.length === 0}>{t('console.copy')}</button>
    <span class="muted" role="status">{hasCopied ? t('console.copied') : ''}</span>
  </div>
  <!-- The box scrolls, so keyboard users must be able to focus it to read older lines. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div
    class="lines mono" bind:this={viewport} {onscroll} role="region" aria-label={t('console.label')}
    tabindex="0"
  >
    {#each lines as line, index (index)}
      <div class={['line', line.stream === 'stderr' && 'line--error']}>
        {#if line.stream === 'stderr'}<span class="sr-only">{t('console.error_line')}</span>{/if}{line.text}
      </div>
    {:else}
      <p class="muted">{t('console.empty')}</p>
    {/each}
  </div>
</div>

<style>
  .console { display: grid; gap: 8px; }
  .tools { display: flex; align-items: center; gap: 8px; justify-content: flex-end; }
  .tools .btn { padding: 4px 10px; font-size: 13px; }
  .lines {
    height: 240px; overflow: auto; padding: 8px 10px; background: var(--carbon);
    border: 1px solid var(--line); border-radius: 6px; font-size: 12px; line-height: 1.5;
  }
  .line { white-space: pre-wrap; overflow-wrap: anywhere; content-visibility: auto; contain-intrinsic-size: auto 18px; }
  .line--error { color: var(--poncho-hi); box-shadow: inset 3px 0 0 var(--poncho-hi); padding-left: 6px; }
</style>
