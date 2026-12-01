<script lang="ts">
  import type { ApiError, InstanceLimitsDto } from '../../../lib/api';
  import { formatMemory } from '../../../lib/format/format';
  import { getLocale, t } from '../../../lib/i18n';
  import { errorMessage } from '../../../lib/i18n/error-message';
  import { MEMORY_STEP_MB, markerPercent, parseWholeNumber } from '../settings-draft';

  interface Props {
    valueMb: number;
    limits: InstanceLimitsDto | null;
    error: ApiError | undefined;
    onchange: (megabytes: number) => void;
  }

  let { valueMb, limits, error, onchange }: Props = $props();

  const min = $derived(limits?.min_memory_mb ?? 512);
  const max = $derived(limits?.max_memory_mb ?? 16384);
  const sliderValue = $derived(Math.min(max, Math.max(min, valueMb)));
  const recommended = $derived(limits?.recommended_memory_mb ?? null);

  // What is typed in the number box stays as typed until it is a whole number the player means.
  function onNumber(event: Event): void {
    const typed = parseWholeNumber((event.currentTarget as HTMLInputElement).value);
    if (typed !== null) onchange(typed);
  }
</script>

<div class="field">
  <label for="memory-number">{t('instance_settings.memory.label')}</label>
  <div class="control">
    <div class="slider">
      <input
        type="range" {min} {max} step={MEMORY_STEP_MB} value={sliderValue} aria-label={t('instance_settings.memory.slider')}
        aria-valuetext={formatMemory(sliderValue, getLocale())}
        oninput={(event) => onchange(Number(event.currentTarget.value))}
      />
      {#if limits && recommended !== null}
        <span class="marker" style:left={`${markerPercent(recommended, limits)}%`} aria-hidden="true"></span>
      {/if}
    </div>
    <input
      id="memory-number" type="number" inputmode="numeric" {min} {max} step={MEMORY_STEP_MB} value={valueMb}
      aria-invalid={error !== undefined} aria-describedby="memory-hint" onchange={onNumber} oninput={onNumber}
    />
    <span class="unit">MB</span>
  </div>
  <p id="memory-hint" class={['hint', error && 'hint--bad']} role={error ? 'alert' : undefined}>
    {#if error}
      {errorMessage(error)}
    {:else if limits && recommended !== null}
      {t('instance_settings.memory.hint', {
        value: formatMemory(valueMb, getLocale()),
        recommended: formatMemory(recommended, getLocale()),
        max: formatMemory(max, getLocale()),
      })}
      {#if valueMb !== recommended}
        <button type="button" class="link" onclick={() => onchange(recommended)}>{t('instance_settings.memory.use_recommended')}</button>
      {/if}
    {/if}
  </p>
</div>

<style>
  .control { display: grid; grid-template-columns: 1fr 84px auto; gap: 10px; align-items: center; }
  .slider { position: relative; padding-bottom: 12px; }
  .slider input[type='range'] { width: 100%; padding: 0; border: 0; background: none; accent-color: var(--poncho); margin: 0; }
  /* The small triangle under the track marks the memory recommended for this computer. */
  .marker {
    position: absolute; bottom: 0; width: 0; height: 0; transform: translateX(-50%);
    border-left: 5px solid transparent; border-right: 5px solid transparent; border-bottom: 7px solid var(--lana);
  }
  .unit { color: var(--muted); font-size: 13.5px; }
  .link { border: 0; background: none; padding: 0; margin-left: 6px; color: var(--poncho-hi); font-weight: 600; text-decoration: underline; cursor: pointer; }
</style>
