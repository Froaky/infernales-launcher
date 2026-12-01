<script lang="ts">
  import type { ModInstallReportDto } from '../../../lib/api';
  import { getLocale, t } from '../../../lib/i18n';
  import { formatSize } from '../../../lib/format/format';
  import { skipMessage } from '../plan-summary';

  interface Props {
    report: ModInstallReportDto;
    ondismiss: () => void;
  }

  let { report, ondismiss }: Props = $props();

  const downloaded = $derived(report.mods.filter((mod) => mod.was_downloaded));
</script>

<div class="result" role="status">
  <p class="ok">
    {#if downloaded.length === 0}
      {t('mods.tray.done_nothing')}
    {:else}
      {t(downloaded.length === 1 ? 'mods.tray.done_one' : 'mods.tray.done_other', { count: downloaded.length, size: formatSize(report.downloaded_bytes, getLocale()) })}
    {/if}
  </p>
  {#if report.mods.length > 0}
    <ul class="mods">
      {#each report.mods as mod (mod.project_id)}
        <li>
          <b>{mod.title}</b> <span class="muted">{mod.version_number}{mod.was_downloaded ? '' : ` · ${t('mods.tray.was_there')}`}</span>
        </li>
      {/each}
    </ul>
  {/if}
  {#if report.skipped.length > 0}
    <ul class="skipped">
      {#each report.skipped as skipped (skipped.project_id)}
        {@const message = skipMessage(skipped)}
        <li>{t(message.key, message.params)}</li>
      {/each}
    </ul>
  {/if}
  <p class="muted small">{t('mods.tray.done_hint')}</p>
  <button type="button" class="btn" onclick={ondismiss}>{t('common.close')}</button>
</div>

<style>
  .result { display: grid; gap: 10px; justify-items: start; }
  .ok { width: 100%; padding: 10px 12px; border-radius: 6px; background: var(--ok-wash); font-weight: 600; }
  .mods { list-style: none; margin: 0; padding: 0; display: grid; gap: 4px; }
  .skipped { margin: 0; padding: 8px 10px 8px 26px; background: var(--warn-wash); border-radius: 6px; font-size: 13.5px; width: 100%; box-sizing: border-box; }
  .small { font-size: 13px; }
</style>
