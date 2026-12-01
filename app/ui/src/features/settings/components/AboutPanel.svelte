<script lang="ts">
  import { onMount } from 'svelte';

  import { getAppVersion } from '../../../lib/api';
  import { t } from '../../../lib/i18n';
  import { LICENSE_NAME, REPOSITORY_ADDRESS } from '../about';

  let version = $state<string | null>(null);

  onMount(async () => {
    try {
      version = await getAppVersion();
    } catch {
      version = null;
    }
  });
</script>

<section class="panel wide" aria-labelledby="about-title">
  <h2 id="about-title">{t('settings.about.title')}</h2>
  <dl>
    <dt>{t('settings.about.version')}</dt>
    <dd class="mono">{version ?? t('settings.about.unknown')}</dd>
    <dt>{t('settings.about.license')}</dt>
    <dd>{LICENSE_NAME}</dd>
    <dt>{t('settings.about.source')}</dt>
    <dd class="mono">{REPOSITORY_ADDRESS}</dd>
  </dl>
  <p class="muted">{t('settings.about.note')}</p>
</section>

<style>
  .panel { grid-column: 1 / -1; padding: 16px 18px; border: 1px solid var(--line); border-radius: 8px; background: var(--s1); }
  h2 { font-size: 26px; margin-bottom: 8px; }
  dl { display: grid; grid-template-columns: max-content 1fr; gap: 6px 16px; margin: 0 0 12px; }
  dt { color: var(--muted); }
  dd { margin: 0; overflow-wrap: anywhere; }
  .mono { font-size: 13px; }
</style>
