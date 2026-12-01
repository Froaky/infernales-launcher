<script lang="ts">
  import type { ModPlanDto, ModPlanEntryDto } from '../../../lib/api';
  import { getLocale, t } from '../../../lib/i18n';
  import { formatSize } from '../../../lib/format/format';
  import { changesOf, skipMessage, summarizePlan, unchangedOf } from '../plan-summary';

  interface Props {
    plan: ModPlanDto;
    /** Takes a mod chosen by the player out of the list; dependencies cannot be taken out alone. */
    onremove?: (entry: ModPlanEntryDto) => void;
  }

  let { plan, onremove }: Props = $props();

  const summary = $derived(summarizePlan(plan));
  const locale = getLocale();

  function actionLabel(entry: ModPlanEntryDto): string {
    return entry.action.kind === 'replace' ? t('mods.tray.action_replace') : t('mods.tray.action_install');
  }
</script>

<ul class="entries" aria-label={t('mods.tray.entries_label')}>
  {#each changesOf(plan) as entry (entry.project.id)}
    <li class={['entry', entry.reason === 'dependency' && 'entry--dep']} data-mod={entry.project.slug}>
      <div class="top">
        <b>{entry.project.title}</b>
        <span class="muted version">{entry.version.number} · {formatSize(entry.version.size, locale)}</span>
      </div>
      <div class="tags">
        <span class="chip chip--ok">{t('mods.tray.compatible')}</span>
        {#if entry.version.channel !== 'release'}<span class="chip chip--warn">{t(`mods.channel.${entry.version.channel}`)}</span>{/if}
        <span class="chip">{actionLabel(entry)}</span>
        {#if entry.reason === 'dependency' && entry.required_by.length > 0}
          <span class="why">{t('mods.tray.needed_by', { mods: entry.required_by.map((mod) => mod.title).join(', ') })}</span>
        {/if}
      </div>
      {#if onremove && entry.reason === 'chosen'}
        <button type="button" class="remove" aria-label={t('mods.tray.remove_pick', { name: entry.project.title })} onclick={() => onremove(entry)}>×</button>
      {/if}
    </li>
  {/each}
</ul>

{#if unchangedOf(plan).length > 0}
  <p class="muted small">{t('mods.tray.already', { mods: unchangedOf(plan).map((entry) => entry.project.title).join(', ') })}</p>
{/if}

{#if plan.skipped.length > 0}
  <div class="skipped" role="status">
    <b>{t('mods.tray.skipped_title')}</b>
    <ul>
      {#each plan.skipped as skipped (skipped.project_id)}
        {@const message = skipMessage(skipped)}
        <li>{t(message.key, message.params)}</li>
      {/each}
    </ul>
  </div>
{/if}

{#if summary.hasChanges}
  <p class="total">
    <b>{t(summary.changes === 1 ? 'mods.tray.total_one' : 'mods.tray.total_other', { count: summary.changes })}</b>
    <span>{formatSize(summary.bytes, locale)}</span>
  </p>
{:else if plan.skipped.length === 0}
  <p class="muted small">{t('mods.tray.nothing_new')}</p>
{/if}

<style>
  .entries { list-style: none; margin: 0; padding: 0; display: grid; gap: 8px; }
  .entry { position: relative; display: grid; gap: 6px; min-width: 0; padding: 10px 34px 10px 12px; background: var(--bg); border: 1px solid var(--line); border-radius: 6px; }
  .entry--dep { border-left: 3px solid var(--warn); }
  .top { display: flex; flex-wrap: wrap; justify-content: space-between; gap: 2px 8px; align-items: baseline; }
  .top b { font-family: var(--f-display); font-weight: 800; font-size: 20px; line-height: 1.1; }
  /* Real version names are long (`mc1.20.1-0.5.12-beta.2-fabric`): they wrap instead of widening the tray. */
  .version { font-size: 12.5px; overflow-wrap: anywhere; }
  .tags { display: flex; flex-wrap: wrap; gap: 4px 6px; align-items: center; }
  .why { font-size: 13px; color: var(--warn); font-weight: 600; }
  .remove {
    position: absolute; top: 6px; right: 6px; width: 24px; height: 24px; border: 0; border-radius: 4px;
    background: none; color: var(--muted); font-size: 18px; line-height: 1; cursor: pointer;
  }
  .remove:hover { background: var(--s2); color: var(--text); }
  .small { font-size: 13px; margin-top: 8px; }
  .skipped { margin-top: 10px; padding: 10px 12px; background: var(--warn-wash); border-radius: 6px; font-size: 13.5px; }
  .skipped ul { margin: 6px 0 0; padding-left: 18px; display: grid; gap: 4px; }
  .total { display: flex; justify-content: space-between; align-items: baseline; margin-top: 12px; padding-top: 10px; border-top: 1px solid var(--line); }
  .total b { font-family: var(--f-display); font-weight: 900; font-size: 26px; }
</style>
