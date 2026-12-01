<script lang="ts">
  import type { GameConsoleStore } from '../../game-console/game-console.store.svelte';
  import GameConsole from '../../game-console/components/GameConsole.svelte';
  import { t } from '../../../lib/i18n';
  import { canRequestPlay, progressFraction } from '../play-machine';
  import type { PlayStore } from '../play.store.svelte';
  import PlayProgress from './PlayProgress.svelte';
  import PlayResult from './PlayResult.svelte';

  interface Props {
    instanceId: string;
    store: PlayStore;
    gameConsole: GameConsoleStore;
    /** Something else is working in this instance (mods are being installed), so it cannot be played now. */
    isBlocked?: boolean;
  }

  let { instanceId, store, gameConsole, isBlocked = false }: Props = $props();

  let isConsoleOpen = $state(false);
  const playState = $derived(store.stateOf(instanceId));
  const fillPercent = $derived(
    playState.phase === 'preparing' ? Math.round((progressFraction(playState.progress) ?? 0) * 100) : 0,
  );
  const canPlay = $derived(canRequestPlay(playState) && !isBlocked);
  const label = $derived(
    playState.phase === 'preparing' ? t(`play.stage.${playState.progress?.stage ?? 'downloading_version'}`) :
    playState.phase === 'launching' ? t('play.starting') :
    playState.phase === 'running' ? t('play.playing') : t('play.play'),
  );
</script>

<div class="play-panel">
  <button type="button" class={['play', playState.phase === 'preparing' && 'play--working']} disabled={!canPlay} onclick={() => store.play(instanceId)}>
    <span class="fill" style:width={`${fillPercent}%`}></span>
    <span class="text">{label}</span>
  </button>

  {#if playState.phase === 'preparing'}
    {#if playState.operation === 'repair'}<p class="repairing">{t('play.repairing')}</p>{/if}
    <PlayProgress
      progress={playState.progress} isCancelling={playState.isCancelling} canCancel={playState.operationId !== null}
      oncancel={() => store.cancel(instanceId)}
    />
  {:else if playState.phase === 'running'}
    <button type="button" class="btn" disabled={playState.isClosing} onclick={() => store.closeGame(instanceId)}>
      {playState.isClosing ? t('play.closing') : t('play.close_game')}
    </button>
  {:else if playState.phase === 'exited' || playState.phase === 'failed' || playState.phase === 'repaired'}
    <PlayResult result={playState} onretry={() => store.retry(instanceId)} ondismiss={() => store.dismiss(instanceId)} />
  {/if}

  <div class="console-block">
    <button type="button" class="btn toggle" aria-expanded={isConsoleOpen} onclick={() => (isConsoleOpen = !isConsoleOpen)}>
      {t('console.title')}
    </button>
    {#if isConsoleOpen}<GameConsole store={gameConsole} {instanceId} />{/if}
  </div>
</div>

<style>
  .play-panel { display: grid; gap: 12px; }
  .play {
    position: relative; overflow: hidden; width: 100%; height: 64px; border: 0; border-radius: 4px;
    background: var(--poncho); color: var(--lana); font-family: var(--f-display); font-weight: 900;
    font-size: 34px; line-height: 1; cursor: pointer;
  }
  /* The stage name is longer than "Play"; the full text is repeated right below. */
  .play--working { font-size: 24px; }
  .play:hover:not(:disabled) { background: var(--poncho-hi); }
  .play:disabled { cursor: default; }
  .fill { position: absolute; inset: 0 auto 0 0; background: var(--poncho-lo); transition: width 0.25s linear; }
  .text { position: relative; padding: 0 12px; display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .repairing { font-weight: 600; color: var(--muted); }
  .console-block { display: grid; gap: 8px; }
  .toggle { justify-self: start; }
</style>
