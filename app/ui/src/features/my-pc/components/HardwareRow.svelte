<script lang="ts">
  import type { HardwareReportDto } from '../../../lib/api';
  import { getLocale, t } from '../../../lib/i18n';
  import { errorMessage } from '../../../lib/i18n/error-message';
  import { sourceOf, type HardwareField } from '../hardware-draft';
  import { hardwareText } from '../hardware-text';
  import type { HardwareStore } from '../hardware.store.svelte';

  interface Props {
    field: HardwareField;
    report: HardwareReportDto;
    store: HardwareStore;
  }

  let { field, report, store }: Props = $props();

  const locale = getLocale();
  const source = $derived(sourceOf(report, field));
  const isEditing = $derived(store.editing === field);
  const label = $derived(t(`my_pc.hardware.field.${field}`));
  const inputId = $derived(`my-pc-field-${field}`);
  const hintId = $derived(`my-pc-hint-${field}`);

  function submit(event: SubmitEvent): void {
    event.preventDefault();
    void store.save();
  }
</script>

<div class="row" data-field={field} data-source={source}>
  <dt>{label}</dt>
  <dd>
    <div class="line">
      <span class="value">{hardwareText(report.effective, field, locale)}</span>
      <span class={['chip', source === 'corrected' && 'chip--warn', source === 'detected' && 'chip--ok']}>{t(`my_pc.hardware.source.${source}`)}</span>
      {#if !isEditing}
        <button type="button" class="btn small" aria-label={t('my_pc.hardware.edit_label', { field: label })} onclick={() => store.startEdit(field)}>
          {t('my_pc.hardware.edit')}
        </button>
        {#if source === 'corrected'}
          <button type="button" class="btn small" onclick={() => void store.useDetected(field)}>{t('my_pc.hardware.use_detected')}</button>
        {/if}
      {/if}
    </div>
    {#if source === 'corrected'}
      <p class="muted small-text">{t('my_pc.hardware.detected_was', { value: hardwareText(report.detected, field, locale) })}</p>
    {/if}
    {#if isEditing}
      <!-- novalidate: the translated message of the core is shown, not the browser's bubble. -->
      <form novalidate onsubmit={submit}>
        <div class="field">
          <label for={inputId}>{t('my_pc.hardware.edit_label', { field: label })}</label>
          {#if field === 'gpu'}
            <textarea
              id={inputId} rows="2" value={store.text} aria-invalid={store.error !== null} aria-describedby={hintId}
              oninput={(event) => store.setText(event.currentTarget.value)}
            ></textarea>
          {:else if field === 'disk'}
            <select id={inputId} value={store.text} aria-describedby={hintId} onchange={(event) => store.setText(event.currentTarget.value)}>
              <option value="">{t('my_pc.hardware.disk.unknown')}</option>
              <option value="ssd">{t('my_pc.hardware.disk.ssd')}</option>
              <option value="hdd">{t('my_pc.hardware.disk.hdd')}</option>
            </select>
          {:else}
            <input
              id={inputId} type="text" autocomplete="off" value={store.text} aria-invalid={store.error !== null} aria-describedby={hintId}
              placeholder={t(`my_pc.hardware.example.${field}`)} oninput={(event) => store.setText(event.currentTarget.value)}
            />
          {/if}
          <p id={hintId} class={['hint', store.error && 'hint--bad']} role={store.error ? 'alert' : undefined}>
            {#if store.error}{errorMessage(store.error)}{:else}{t(`my_pc.hardware.hint.${field}`)}{/if}
          </p>
        </div>
        <div class="actions">
          <button type="submit" class="btn btn--red small" disabled={store.isSaving}>{store.isSaving ? t('my_pc.hardware.saving') : t('common.save')}</button>
          <button type="button" class="btn small" disabled={store.isSaving} onclick={() => store.cancelEdit()}>{t('common.cancel')}</button>
        </div>
      </form>
    {/if}
  </dd>
</div>

<style>
  .row { display: grid; grid-template-columns: 160px minmax(0, 1fr); gap: 4px 16px; padding: 10px 0; border-top: 1px solid var(--line); }
  dt { color: var(--muted); font-weight: 600; font-size: 14px; padding-top: 4px; }
  dd { margin: 0; display: grid; gap: 6px; min-width: 0; }
  .line { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 10px; }
  .value { font-weight: 600; overflow-wrap: anywhere; }
  .small { padding: 4px 10px; font-size: 13px; }
  .small-text { font-size: 13px; }
  form { display: grid; gap: 8px; max-width: 460px; }
  .field { margin-bottom: 0; }
  textarea, select {
    width: 100%; padding: 8px 10px; background: var(--bg); color: var(--text); border: 1px solid var(--line);
    border-radius: 4px; font: inherit;
  }
  textarea[aria-invalid='true'] { border-color: var(--poncho-hi); }
  .actions { display: flex; gap: 8px; }
</style>
