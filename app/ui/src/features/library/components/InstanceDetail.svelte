<script lang="ts">
  import type { Snippet } from 'svelte';

  import type { InstanceDto } from '../../../lib/api';
  import { formatMemory, formatTimeAgo } from '../../../lib/format/format';
  import { getLocale, t } from '../../../lib/i18n';
  import { posterColorNumber } from '../selection';

  interface Props {
    instance: InstanceDto;
    /** The play controls, drawn by the play feature. */
    playPanel: Snippet;
    /** The actions and settings of the instance, drawn by their own features. */
    manage: Snippet;
    /** Why this instance cannot be deleted right now, or `null` when it can. */
    deleteBlockedReason: string | null;
    /** How many mods the instance has; `undefined` when it has no loader or was not read. */
    modCount?: number;
    /** Opens the Mods tab on this instance. */
    onopenmods: () => void;
    /** Opens "Mi PC" on this instance, to tune it for the computer. */
    onopenmypc: () => void;
    ondelete: () => void;
  }

  let { instance, playPanel, manage, deleteBlockedReason, modCount, onopenmods, onopenmypc, ondelete }: Props = $props();

  const nowSeconds = Math.floor(Date.now() / 1000);
  const lastPlayed = $derived(
    instance.last_played === null
      ? t('library.never_played')
      : formatTimeAgo(instance.last_played, nowSeconds, getLocale()),
  );
  const created = $derived(formatTimeAgo(instance.created_at, nowSeconds, getLocale()));
</script>

<aside class="detail" aria-label={t('library.detail_label')}>
  <div class="hero" style:--c={`var(--poster-${posterColorNumber(instance.id)})`}>
    <h2>{instance.name}</h2>
    <div class="chips">
      <span class="chip">{instance.version}</span>
      {#if instance.loader === 'vanilla'}
        <span class="chip">{t('library.no_mods')}</span>
      {:else}
        <span class="chip">{t(`library.loader.${instance.loader}`)}</span>
        {#if modCount !== undefined}<span class="chip">{t(modCount === 1 ? 'library.mods_count_one' : 'library.mods_count_other', { count: modCount })}</span>{/if}
      {/if}
      <span class="chip">{formatMemory(instance.memory_mb, getLocale())}</span>
    </div>
    <div class="franja"></div>
  </div>
  <div class="body">
    {@render playPanel()}
    <div class="links">
      <button type="button" class="btn" onclick={onopenmods}>
        {instance.loader === 'vanilla' ? t('library.add_mods') : t('library.open_mods')}
      </button>
      <button type="button" class="btn" data-action="open-my-pc" onclick={onopenmypc}>{t('library.optimize_for_pc')}</button>
    </div>
    <dl class="stats">
      <div class="stat"><dd>{lastPlayed}</dd><dt>{t('library.last_played')}</dt></div>
      <div class="stat"><dd>{created}</dd><dt>{t('library.created')}</dt></div>
    </dl>
    {@render manage()}
    <div class="danger">
      <button
        type="button" class="btn btn--danger" disabled={deleteBlockedReason !== null}
        aria-describedby={deleteBlockedReason ? 'delete-blocked' : undefined} onclick={ondelete}
      >{t('library.delete')}</button>
      {#if deleteBlockedReason}<p id="delete-blocked" class="hint">{deleteBlockedReason}</p>{/if}
    </div>
  </div>
</aside>

<style>
  .detail { border-left: 1px solid var(--line); background: var(--s1); display: flex; flex-direction: column; min-height: 0; }
  .hero { overflow: hidden; background: var(--c); color: var(--lana); padding: 22px 22px 0; }
  h2 { font-size: 56px; font-weight: 900; line-height: 0.9; overflow-wrap: anywhere; }
  .chips { margin-top: 12px; display: flex; flex-wrap: wrap; gap: 6px; }
  .hero .franja { margin: 20px -22px 0; }
  .body { padding: 18px 22px; overflow: auto; flex: 1; display: grid; gap: 18px; align-content: start; }
  .stats { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; margin: 0; }
  .stat { background: var(--bg); border: 1px solid var(--line); border-radius: 6px; padding: 10px 12px; display: flex; flex-direction: column-reverse; }
  .stat dd { margin: 0; font-family: var(--f-display); font-weight: 800; font-size: 24px; line-height: 1.1; }
  .stat dt { color: var(--muted); font-size: 13px; }
  .links { display: flex; flex-wrap: wrap; gap: 8px; }
  .danger { display: grid; gap: 6px; justify-items: start; }
  @media (max-width: 1100px) {
    .detail { border-left: 0; border-top: 1px solid var(--line); min-height: auto; }
    .body { overflow: visible; }
  }
</style>
