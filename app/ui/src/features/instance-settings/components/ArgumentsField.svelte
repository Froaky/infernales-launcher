<script lang="ts">
  import type { ApiError, InstanceLimitsDto } from '../../../lib/api';
  import { t } from '../../../lib/i18n';
  import { errorMessage } from '../../../lib/i18n/error-message';

  interface Props {
    text: string;
    limits: InstanceLimitsDto | null;
    error: ApiError | undefined;
    onchange: (text: string) => void;
  }

  let { text, limits, error, onchange }: Props = $props();

  // A core error must not stay hidden inside a folded section.
  const isOpen = $derived(text.trim() !== '' || error !== undefined);
</script>

<details class="advanced" open={isOpen || undefined}>
  <summary>{t('instance_settings.arguments.title')}</summary>
  <div class="field">
    <p class="warning">{t('instance_settings.arguments.warning')}</p>
    <label for="jvm-arguments">{t('instance_settings.arguments.label')}</label>
    <textarea
      id="jvm-arguments" rows="4" spellcheck="false" autocomplete="off" class="mono" value={text}
      aria-invalid={error !== undefined} aria-describedby="jvm-hint" placeholder="-XX:+UseG1GC"
      oninput={(event) => onchange(event.currentTarget.value)}
    ></textarea>
    <p id="jvm-hint" class={['hint', error && 'hint--bad']} role={error ? 'alert' : undefined}>
      {#if error}
        {errorMessage(error)}
      {:else}
        {t('instance_settings.arguments.hint', {
          count: limits?.max_jvm_arguments ?? 32,
          length: limits?.max_jvm_argument_length ?? 256,
        })}
      {/if}
    </p>
  </div>
</details>

<style>
  .advanced { border: 1px solid var(--line); border-radius: 6px; background: var(--bg); }
  summary { padding: 9px 12px; font-weight: 600; cursor: pointer; }
  .field { padding: 0 12px 4px; margin-bottom: 8px; }
  .warning { padding: 9px 11px; border-radius: 6px; background: var(--warn-wash); border: 1px solid var(--warn); font-size: 13.5px; }
  textarea {
    width: 100%; resize: vertical; padding: 9px 11px; background: var(--s1); color: var(--text);
    border: 1px solid var(--line); border-radius: 4px; font-size: 12.5px;
  }
  textarea:focus-visible { border-color: var(--poncho-hi); }
  textarea[aria-invalid='true'] { border-color: var(--poncho-hi); }
</style>
