<script lang="ts">
  import type { TuningReportDto } from '../../../lib/api';
  import { t } from '../../../lib/i18n';
  import { reasonText } from '../tuning-logic';
  import Section from './Section.svelte';

  /** The report of the chosen instance, or `null` while it is not known: the class does not depend on the instance. */
  let { report }: { report: TuningReportDto | null } = $props();
</script>

<Section id="my-pc-tier" title={t('my_pc.tier.title')} intro={t('my_pc.tier.intro')}>
  {#if report === null}
    <p class="muted">{t('my_pc.tier.waiting')}</p>
  {:else}
    <p class="tier" data-tier={report.tier}>
      <span class="muted">{t('my_pc.tier.label')}</span>
      <strong>{t(`tuning.class.${report.tier}`)}</strong>
    </p>
    <ul aria-label={t('my_pc.tier.factors_label')}>
      {#each report.factors as factor (factor.subject)}
        <li data-subject={factor.subject}>
          <b>{t(`my_pc.tier.subject.${factor.subject}`)}</b>
          <span>{reasonText(factor.reason)}</span>
          <span class="chip">{t('my_pc.tier.allows', { tier: t(`tuning.class.${factor.allows_up_to}`) })}</span>
        </li>
      {/each}
    </ul>
  {/if}
</Section>

<style>
  .tier { display: flex; align-items: baseline; gap: 10px; }
  strong { font-family: var(--f-display); font-weight: 900; font-size: 52px; line-height: 1; }
  ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 8px; }
  li { display: grid; grid-template-columns: 130px minmax(0, 1fr) auto; gap: 4px 14px; align-items: baseline; padding: 8px 0; border-top: 1px solid var(--line); }
  li b { font-weight: 700; }
  @media (max-width: 1100px) {
    li { grid-template-columns: 1fr; }
  }
</style>
