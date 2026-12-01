<script lang="ts">
  import type { InstanceDto } from '../../../lib/api';
  import { t } from '../../../lib/i18n';
  import ErrorNotice from '../../../lib/ui/ErrorNotice.svelte';
  import type { InstanceActionsStore } from '../instance-actions.store.svelte';

  interface Props {
    instance: InstanceDto;
    store: InstanceActionsStore;
    /** Whether the instance installs, repairs or plays: it cannot be renamed, copied or repaired. */
    isBusy: boolean;
  }

  let { instance, store, isBusy }: Props = $props();
</script>

<section class="actions" aria-label={t('instance_actions.title')}>
  <div class="group">
    <button type="button" class="btn" disabled={isBusy} aria-describedby={isBusy ? 'actions-busy' : undefined} onclick={() => store.openRename(instance)}>
      {t('instance_actions.rename')}
    </button>
    <button type="button" class="btn" disabled={isBusy} aria-describedby={isBusy ? 'actions-busy' : undefined} onclick={() => store.openDuplicate(instance)}>
      {t('instance_actions.duplicate')}
    </button>
    <button type="button" class="btn" disabled={isBusy} aria-describedby={isBusy ? 'actions-busy' : undefined} onclick={() => store.openRepair(instance)}>
      {t('instance_actions.repair')}
    </button>
  </div>
  <div class="group">
    <button type="button" class="btn" onclick={() => store.openFolder(instance.id, 'game')}>{t('instance_actions.open_game_folder')}</button>
    <button type="button" class="btn" onclick={() => store.openFolder(instance.id, 'logs')}>{t('instance_actions.open_logs_folder')}</button>
  </div>
  {#if isBusy}<p id="actions-busy" class="hint">{t('instance_actions.busy')}</p>{/if}
  {#if store.folderError}<ErrorNotice error={store.folderError} />{/if}
</section>

<style>
  .actions { display: grid; gap: 8px; }
  .group { display: flex; flex-wrap: wrap; gap: 8px; }
  .btn { padding: 7px 12px; font-size: 14px; }
</style>
