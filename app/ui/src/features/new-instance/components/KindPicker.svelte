<script lang="ts">
  import { t } from '../../../lib/i18n';
  import type { Kind } from '../new-instance.store.svelte';

  interface Props {
    kind: Kind;
    onchange: (kind: Kind) => void;
  }

  let { kind, onchange }: Props = $props();

  /** The ways to start. "A ready pack" belongs to a later milestone and shows as soon. */
  const OPTIONS = [
    { id: 'vanilla', isAvailable: true },
    { id: 'mods', isAvailable: false },
    { id: 'pack', isAvailable: false },
  ] as const;
</script>

<fieldset class="kinds">
  <legend class="label">{t('new_instance.kind_label')}</legend>
  {#each OPTIONS as option (option.id)}
    <!-- Native radios: the arrow keys move between the options and Space chooses. -->
    <label class={['kind', !option.isAvailable && 'kind--off']}>
      <input
        type="radio" name="kind" value={option.id} disabled={!option.isAvailable}
        checked={kind === option.id} onchange={() => option.id !== 'pack' && onchange(option.id)}
      />
      <span class={['gi', `gi--${option.id}`]} aria-hidden="true"></span>
      <b>{t(`new_instance.kind.${option.id}`)}</b>
      <span class="muted text">{t(`new_instance.kind.${option.id}_text`)}</span>
      {#if !option.isAvailable}<span class="chip">{t('common.soon')}</span>{/if}
    </label>
  {/each}
</fieldset>

<style>
  .label { font-weight: 600; font-size: 14px; padding: 0; margin-bottom: 8px; }
  .kinds { display: grid; grid-template-columns: repeat(3, 1fr); gap: 10px; border: 0; margin: 0 0 16px; padding: 0; min-width: 0; }
  .kind {
    position: relative; display: grid; grid-template-columns: 34px 1fr; gap: 2px 10px; align-items: center;
    padding: 12px; border: 2px solid var(--line); border-radius: 8px; background: var(--bg); cursor: pointer;
  }
  .kind:has(input:checked) { border-color: var(--poncho); background: var(--s2); }
  .kind:has(input:focus-visible) { outline: 3px solid var(--poncho-hi); outline-offset: 2px; }
  .kind--off { opacity: 0.6; cursor: default; }
  input { position: absolute; opacity: 0; inset: 0; margin: 0; cursor: inherit; }
  b { font-family: var(--f-display); font-weight: 800; font-size: 21px; line-height: 1; }
  .text { grid-column: 1 / -1; font-size: 13px; line-height: 1.3; margin-top: 6px; }
  .chip { grid-column: 1 / -1; justify-self: start; }
  .gi { width: 34px; height: 34px; border-radius: 5px; }
  .gi--vanilla { background: var(--poster-3); }
  .gi--mods { background: var(--poster-5); }
  .gi--pack { background: var(--poster-4); }
</style>
