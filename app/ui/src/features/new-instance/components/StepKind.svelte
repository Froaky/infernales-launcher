<script lang="ts">
  import { t } from '../../../lib/i18n';

  /** The ways to start. Only plain Minecraft exists in this version of the app. */
  const OPTIONS = [
    { id: 'vanilla', isAvailable: true },
    { id: 'mods', isAvailable: false },
    { id: 'pack', isAvailable: false },
  ] as const;
</script>

<div class="opts">
  {#each OPTIONS as option (option.id)}
    <button
      type="button" class="opt" aria-pressed={option.isAvailable} disabled={!option.isAvailable}
    >
      <span class={['gi', `gi--${option.id}`]} aria-hidden="true"></span>
      <span>
        <b>{t(`new_instance.kind.${option.id}`)}</b>
        <span class="muted">{t(`new_instance.kind.${option.id}_text`)}</span>
      </span>
      {#if !option.isAvailable}<span class="chip">{t('common.soon')}</span>{/if}
    </button>
  {/each}
</div>

<style>
  .opts { display: grid; gap: 10px; }
  .opt {
    display: grid; grid-template-columns: 52px 1fr auto; gap: 14px; align-items: center; text-align: left;
    padding: 14px; border: 2px solid var(--line); border-radius: 8px; background: var(--bg);
  }
  .opt[aria-pressed='true'] { border-color: var(--poncho); background: var(--s2); }
  .opt:disabled { opacity: 0.75; }
  .opt b { font-family: var(--f-display); font-weight: 800; font-size: 26px; line-height: 1; display: block; }
  .gi { width: 52px; height: 52px; border-radius: 6px; }
  .gi--vanilla { background: var(--poster-3); }
  .gi--mods { background: var(--poster-5); }
  .gi--pack { background: var(--poster-4); }
</style>
