<script lang="ts">
  import { t } from '../../../lib/i18n';
  import ErrorNotice from '../../../lib/ui/ErrorNotice.svelte';
  import { HARDWARE_FIELDS } from '../hardware-draft';
  import type { HardwareStore } from '../hardware.store.svelte';
  import HardwareRow from './HardwareRow.svelte';
  import Section from './Section.svelte';

  let { store }: { store: HardwareStore } = $props();

  const state = $derived(store.state);
</script>

<Section id="my-pc-hardware" title={t('my_pc.hardware.title')} intro={t('my_pc.hardware.intro')}>
  {#if state.status === 'failed'}
    <ErrorNotice error={state.error} />
    <button type="button" class="btn retry" onclick={() => void store.load()}>{t('common.retry')}</button>
  {:else if state.status === 'ready'}
    <dl>
      {#each HARDWARE_FIELDS as field (field)}
        <HardwareRow {field} report={state.report} {store} />
      {/each}
    </dl>
  {:else}
    <p class="muted" role="status">{t('my_pc.hardware.loading')}</p>
  {/if}
</Section>

<style>
  dl { margin: 0; }
  .retry { justify-self: start; }
</style>
