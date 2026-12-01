<script lang="ts">
  import { t } from '../../../lib/i18n';
  import { NETWORK_SERVICES } from '../network-domains';
</script>

<section class="panel wide" aria-labelledby="network-title">
  <h2 id="network-title">{t('settings.network.title')}</h2>
  <p class="muted">{t('settings.network.intro')}</p>
  <table>
    <thead>
      <tr><th scope="col">{t('settings.network.service')}</th><th scope="col">{t('settings.network.domains')}</th></tr>
    </thead>
    <tbody>
      {#each NETWORK_SERVICES as service (service.id)}
        <tr>
          <th scope="row">
            {t(`settings.network.service.${service.id}`)}
            <small class="muted">{t(`settings.network.service.${service.id}_purpose`)}</small>
          </th>
          <td><ul class="mono">{#each service.domains as domain (domain)}<li>{domain}</li>{/each}</ul></td>
        </tr>
      {/each}
    </tbody>
  </table>
  <ul class="promises">
    <li><span class="chip chip--ok">{t('settings.network.blocked_badge')}</span> {t('settings.network.blocked')}</li>
    <li><span class="chip">{t('settings.network.telemetry_badge')}</span> {t('settings.network.telemetry')}</li>
    <li>{t('settings.network.hardware')}</li>
    <li>{t('settings.network.data')}</li>
  </ul>
</section>

<style>
  .panel { grid-column: 1 / -1; padding: 16px 18px; border: 1px solid var(--line); border-radius: 8px; background: var(--s1); }
  h2 { font-size: 26px; margin-bottom: 4px; }
  table { width: 100%; border-collapse: collapse; margin: 12px 0; }
  th, td { padding: 8px; border-top: 1px solid var(--line); text-align: left; vertical-align: top; }
  thead th { border-top: 0; color: var(--muted); font-size: 13px; }
  tbody th { display: grid; gap: 2px; font-weight: 600; width: 38%; }
  tbody th small { font-weight: 400; font-size: 13.5px; }
  td ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 2px; font-size: 13px; }
  .promises { list-style: none; margin: 0; padding: 0; display: grid; gap: 8px; }
  .promises .chip { margin-right: 6px; }
</style>
