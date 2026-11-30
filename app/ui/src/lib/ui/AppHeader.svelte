<script lang="ts">
  import logo from '../../assets/logo.svg';
  import { t } from '../i18n';

  /** Sections of the app. Only the library exists so far; the others are placeholders. */
  const TABS = ['library', 'mods', 'servers', 'my_pc', 'settings'] as const;
  const ACTIVE_TAB = 'library';
</script>

<header>
  <div class="franja"></div>
  <div class="bar">
    <div class="brand"><img src={logo} alt="" width="28" height="28" />{t('app.name')}</div>
    <nav class="tabs" aria-label={t('nav.label')}>
      {#each TABS as tab (tab)}
        <button
          type="button"
          aria-current={tab === ACTIVE_TAB ? 'page' : undefined}
          disabled={tab !== ACTIVE_TAB}
        >
          {t(`nav.${tab}`)}
        </button>
      {/each}
    </nav>
  </div>
</header>

<style>
  .bar { display: flex; align-items: center; gap: 28px; padding: 0 22px; height: 58px; background: var(--s1); border-bottom: 1px solid var(--line); }
  .brand { display: flex; align-items: center; gap: 9px; font-family: var(--f-display); font-weight: 900; font-size: 26px; }
  .tabs { display: flex; gap: 4px; height: 100%; }
  .tabs button { border: 0; background: none; padding: 0 16px; color: var(--muted); font-weight: 600; border-bottom: 3px solid transparent; margin-top: 3px; cursor: pointer; }
  .tabs button[aria-current='page'] { color: var(--text); border-bottom-color: var(--poncho); }
  .tabs button:hover:not(:disabled) { color: var(--text); }
  .tabs button:disabled:not([aria-current]) { cursor: default; opacity: 0.55; }
</style>
