<script lang="ts">
  import { t } from '../../../lib/i18n';
  import ErrorNotice from '../../../lib/ui/ErrorNotice.svelte';
  import { LANGUAGES, ON_GAME_START_OPTIONS, type SettingsStore } from '../settings.store.svelte';
  import AboutPanel from './AboutPanel.svelte';
  import NetworkPanel from './NetworkPanel.svelte';

  let { store }: { store: SettingsStore } = $props();
</script>

<section class="page" aria-labelledby="settings-title">
  <header class="head"><h1 id="settings-title">{t('settings.title')}</h1></header>
  {#if store.error}<ErrorNotice error={store.error} />{/if}

  <div class="grid">
    <fieldset class="panel">
      <legend><h2>{t('settings.language.title')}</h2></legend>
      <p class="muted">{t('settings.language.help')}</p>
      <div class="choices">
        {#each LANGUAGES as language (language)}
          <label class="choice">
            <input
              type="radio" name="language" value={language} checked={store.saved.language === language}
              disabled={store.isSaving} onchange={() => store.setLanguage(language)}
            />
            <span class="label">{t(`settings.language.${language}`)}</span>
          </label>
        {/each}
      </div>
    </fieldset>

    <fieldset class="panel">
      <legend><h2>{t('settings.on_game_start.title')}</h2></legend>
      <p class="muted">{t('settings.on_game_start.help')}</p>
      <div class="choices">
        {#each ON_GAME_START_OPTIONS as option (option)}
          <label class="choice">
            <input
              type="radio" name="on-game-start" value={option} checked={store.saved.on_game_start === option}
              disabled={store.isSaving} onchange={() => store.setOnGameStart(option)}
            />
            <span class="label">
              {t(`settings.on_game_start.${option}`)}
              <small class="muted">{t(`settings.on_game_start.${option}_text`)}</small>
            </span>
          </label>
        {/each}
      </div>
      <p class="note">{t('settings.on_game_start.note')}</p>
    </fieldset>

    <NetworkPanel />
    <AboutPanel />
  </div>
</section>

<style>
  .page { height: 100%; overflow: auto; padding: 24px 28px 32px; display: grid; gap: 16px; align-content: start; }
  h1 { font-size: 44px; line-height: 1; }
  .grid { display: grid; grid-template-columns: 1fr 1fr; gap: 16px; align-items: start; }
  .panel { margin: 0; min-width: 0; padding: 16px 18px; border: 1px solid var(--line); border-radius: 8px; background: var(--s1); }
  legend { padding: 0; float: left; width: 100%; margin-bottom: 4px; }
  legend + * { clear: both; }
  h2 { font-size: 26px; }
  .choices { display: grid; gap: 8px; margin-top: 12px; }
  .choice {
    display: flex; gap: 12px; align-items: flex-start; padding: 10px 12px; border: 1px solid var(--line);
    border-radius: 6px; background: var(--bg); cursor: pointer;
  }
  .choice:has(input:checked) { border-color: var(--poncho); background: var(--s2); }
  .choice:has(input:focus-visible) { outline: 3px solid var(--poncho-hi); outline-offset: 2px; }
  .choice input { margin-top: 3px; accent-color: var(--poncho); }
  .label { display: grid; gap: 2px; font-weight: 600; }
  .label small { font-weight: 400; font-size: 13.5px; }
  .note { margin-top: 12px; padding: 10px 12px; border-radius: 6px; background: var(--shade); font-size: 13.5px; }
  @media (max-width: 1100px) { .grid { grid-template-columns: 1fr; } }
</style>
