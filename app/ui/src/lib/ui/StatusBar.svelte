<script lang="ts">
  import { t } from '../i18n';
</script>

<footer>
  <span><span class="dot" aria-hidden="true"></span>{t('status.domains')}</span>
  <span>{t('status.no_telemetry')}</span>
</footer>

<style>
  footer {
    flex: none; display: flex; gap: 22px; align-items: center; padding: 0 16px;
    height: 32px; background: var(--carbon); color: var(--muted); font-size: 12.5px;
  }
  .dot {
    display: inline-block; width: 9px; height: 9px; border-radius: 50%;
    background: var(--ok); margin-right: 8px;
  }
</style>
