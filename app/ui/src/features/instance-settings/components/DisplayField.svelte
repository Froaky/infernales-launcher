<script lang="ts">
  import type { ApiError, InstanceLimitsDto } from '../../../lib/api';
  import { t } from '../../../lib/i18n';
  import { errorMessage } from '../../../lib/i18n/error-message';
  import type { DisplayChoice, SettingsDraft } from '../settings-draft';

  interface Props {
    draft: SettingsDraft;
    limits: InstanceLimitsDto | null;
    error: ApiError | undefined;
    onchange: (changes: Partial<SettingsDraft>) => void;
  }

  let { draft, limits, error, onchange }: Props = $props();

  const CHOICES: readonly DisplayChoice[] = ['game_default', 'window', 'fullscreen'];
</script>

<fieldset>
  <legend>{t('instance_settings.display.label')}</legend>
  <div class="choices">
    {#each CHOICES as choice (choice)}
      <label class="choice">
        <input type="radio" name="display" value={choice} checked={draft.display === choice} onchange={() => onchange({ display: choice })} />
        {t(`instance_settings.display.${choice}`)}
      </label>
    {/each}
  </div>
  {#if draft.display === 'window'}
    <div class="size">
      <label>
        {t('instance_settings.display.width')}
        <input
          type="text" inputmode="numeric" value={draft.widthText} aria-invalid={error !== undefined}
          aria-describedby="display-hint" oninput={(event) => onchange({ widthText: event.currentTarget.value })}
        />
      </label>
      <span aria-hidden="true">×</span>
      <label>
        {t('instance_settings.display.height')}
        <input
          type="text" inputmode="numeric" value={draft.heightText} aria-invalid={error !== undefined}
          aria-describedby="display-hint" oninput={(event) => onchange({ heightText: event.currentTarget.value })}
        />
      </label>
      <span class="unit">px</span>
    </div>
  {/if}
  <p id="display-hint" class={['hint', error && 'hint--bad']} role={error ? 'alert' : undefined}>
    {#if error}
      {errorMessage(error)}
    {:else if draft.display === 'window' && limits}
      {t('instance_settings.display.hint', { min: limits.min_window_side, max: limits.max_window_side })}
    {:else}
      {t(`instance_settings.display.${draft.display}_text`)}
    {/if}
  </p>
</fieldset>

<style>
  fieldset { border: 0; padding: 0; margin: 0 0 14px; min-width: 0; }
  legend { padding: 0; margin-bottom: 6px; font-weight: 600; font-size: 14px; }
  .choices { display: flex; flex-wrap: wrap; gap: 6px 16px; }
  .choice { display: flex; gap: 6px; align-items: center; cursor: pointer; }
  .choice input { accent-color: var(--poncho); }
  .size { display: flex; align-items: flex-end; gap: 8px; margin-top: 10px; }
  .size label { display: grid; gap: 4px; font-size: 13px; color: var(--muted); }
  .size input {
    width: 84px; padding: 8px 10px; background: var(--bg); color: var(--text); border: 1px solid var(--line);
    border-radius: 4px; font: inherit;
  }
  .size input:focus-visible { border-color: var(--poncho-hi); }
  .size input[aria-invalid='true'] { border-color: var(--poncho-hi); }
  .size span { padding-bottom: 8px; }
  .hint { margin-top: 6px; }
</style>
