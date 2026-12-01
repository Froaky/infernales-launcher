<script lang="ts">
  import { t } from '../../../lib/i18n';

  interface Props {
    /** `vanilla`: the instance is plain Minecraft. `none`: there is no instance at all. */
    reason: 'vanilla' | 'none';
    oncreate: () => void;
  }

  let { reason, oncreate }: Props = $props();

  const prefix = $derived(reason === 'vanilla' ? 'mods.needs_loader' : 'mods.no_instance');
</script>

<div class="gate">
  <h2>{t(`${prefix}_title`)}</h2>
  <p class="muted">{t(`${prefix}_text`)}</p>
  <button type="button" class="btn btn--red btn--big" onclick={oncreate}>{t('mods.create_with_mods')}</button>
</div>

<style>
  .gate {
    display: grid; gap: 12px; justify-items: start; padding: 28px; border: 2px dashed var(--line);
    border-radius: 8px; max-width: 560px;
  }
  h2 { font-size: 38px; line-height: 1; }
</style>
