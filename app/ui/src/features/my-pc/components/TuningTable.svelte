<script lang="ts">
  import type { SettingDto, TuningReportDto } from '../../../lib/api';
  import { getLocale, t } from '../../../lib/i18n';
  import { isTickable, reasonText, valueText } from '../tuning-logic';

  interface Props {
    report: TuningReportDto;
    ticks: ReadonlySet<SettingDto>;
    /** Whether the table is read-only because an action is running or the instance is busy. */
    isLocked: boolean;
    ontoggle: (setting: SettingDto) => void;
  }

  let { report, ticks, isLocked, ontoggle }: Props = $props();

  const locale = getLocale();
</script>

<div class="scroll">
  <table>
    <caption class="sr-only">{t('my_pc.tuning.table_label')}</caption>
    <thead>
      <tr>
        <th scope="col">{t('my_pc.col.apply')}</th>
        <th scope="col">{t('my_pc.col.setting')}</th>
        <th scope="col">{t('my_pc.col.current')}</th>
        <th scope="col">{t('my_pc.col.recommended')}</th>
        <th scope="col">{t('my_pc.col.reason')}</th>
      </tr>
    </thead>
    <tbody>
      {#each report.recommendations as row (row.setting)}
        {@const name = t(`tuning.setting.${row.setting}`)}
        {@const tickable = isTickable(row)}
        <tr data-setting={row.setting}>
          <td>
            <input
              type="checkbox" checked={tickable && ticks.has(row.setting)} disabled={!tickable || isLocked}
              aria-label={t('my_pc.row.aria', { setting: name })} aria-describedby={`my-pc-why-${row.setting}`}
              onchange={() => ontoggle(row.setting)}
            />
          </td>
          <th scope="row">{name}</th>
          <td class="value">{valueText(row.current, locale)}</td>
          <td class="value">{valueText(row.recommended, locale)}</td>
          <td id={`my-pc-why-${row.setting}`} class="why">
            <p>{reasonText(row.reason)}</p>
            {#if !row.is_applicable}
              <p><span class="chip chip--warn">{t('my_pc.row.not_applicable')}</span></p>
            {:else if !row.is_change}
              <p><span class="chip chip--ok">{t('my_pc.row.already')}</span></p>
            {:else if row.setting === 'performance_mods'}
              <p><span class="chip">{t('my_pc.row.mods_note')}</span></p>
            {/if}
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
</div>

<style>
  .scroll { overflow-x: auto; }
  table { width: 100%; border-collapse: collapse; }
  th, td { text-align: left; vertical-align: top; padding: 10px 10px; border-top: 1px solid var(--line); }
  thead th { border-top: 0; color: var(--muted); font-size: 13px; font-weight: 600; }
  tbody th { font-weight: 700; min-width: 130px; }
  input[type='checkbox'] { width: 20px; height: 20px; accent-color: var(--poncho); cursor: pointer; margin: 0; }
  input[type='checkbox']:disabled { cursor: default; }
  .value { font-weight: 600; overflow-wrap: anywhere; min-width: 90px; }
  .why { color: var(--muted); font-size: 14px; min-width: 240px; }
  .why p + p { margin-top: 6px; }
</style>
