<script lang="ts">
  import { onMount, untrack } from 'svelte';

  import type { InstanceDto } from '../../../lib/api';
  import { t } from '../../../lib/i18n';
  import type { HardwareStore } from '../hardware.store.svelte';
  import type { TuningStore } from '../tuning.store.svelte';
  import HardwarePanel from './HardwarePanel.svelte';
  import TierPanel from './TierPanel.svelte';
  import TuningPanel from './TuningPanel.svelte';
  import UndoDialog from './UndoDialog.svelte';

  interface Props {
    hardware: HardwareStore;
    tuning: TuningStore;
    /** The instances of the library that can be read. */
    instances: readonly InstanceDto[];
    /** The one selected in the library, used when the screen opens without an instance. */
    preferredId: string | null;
    /** Whether the screen is the open section; it stays mounted while hidden. */
    isVisible: boolean;
    isBusy: (instanceId: string) => boolean;
    oncreatewithmods: () => void;
  }

  let { hardware, tuning, instances, preferredId, isVisible, isBusy, oncreatewithmods }: Props = $props();

  // The computer is read when this screen is first shown, never before (nothing runs at startup).
  onMount(() => void hardware.load());

  // The library may learn about an instance a moment after the screen was asked to open on it.
  $effect(() => {
    void instances;
    untrack(() => tuning.ensureInstance(preferredId));
  });

  // Coming back to the screen reads the recommendation again: the instance may have changed meanwhile.
  $effect(() => {
    if (isVisible) untrack(() => tuning.refreshIfLoaded());
  });
</script>

<section class="my-pc" aria-labelledby="my-pc-title">
  <div class="page">
    <header class="head">
      <h1 id="my-pc-title">{t('nav.my_pc')}</h1>
      <p class="muted">{t('my_pc.intro')} <b>{t('my_pc.privacy')}</b></p>
    </header>
    <HardwarePanel store={hardware} />
    <TierPanel report={tuning.report} />
    <TuningPanel store={tuning} {instances} {isBusy} {oncreatewithmods} />
  </div>
</section>
<UndoDialog store={tuning} />

<style>
  .my-pc { height: 100%; overflow: auto; padding: 24px 28px 32px; }
  .page { display: grid; gap: 16px; max-width: 1040px; margin: 0 auto; }
  .head { display: grid; gap: 6px; }
  h1 { font-size: 44px; line-height: 1; }
  .head b { color: var(--text); font-weight: 600; }
</style>
