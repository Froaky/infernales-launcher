<script lang="ts">
  import type { InstanceDto } from '../../../lib/api';
  import { t } from '../../../lib/i18n';

  interface Props {
    instances: readonly InstanceDto[];
    selectedId: string | null;
    isLocked: boolean;
    onselect: (id: string) => void;
  }

  let { instances, selectedId, isLocked, onselect }: Props = $props();

  const selected = $derived(instances.find((instance) => instance.id === selectedId));

  function label(instance: InstanceDto): string {
    return `${instance.name} · ${instance.version} · ${t(`library.loader.${instance.loader}`)}`;
  }
</script>

<div class="picker">
  {#if instances.length <= 1}
    <!-- With a single instance there is nothing to choose: it is shown, already chosen. -->
    {#if selected}<span class="muted">{t('mods.instance_label')}</span> <b>{label(selected)}</b>{/if}
  {:else}
    <label for="mods-instance" class="muted">{t('mods.instance_label')}</label>
    <select id="mods-instance" value={selectedId ?? ''} disabled={isLocked} onchange={(event) => onselect(event.currentTarget.value)}>
      {#each instances as instance (instance.id)}
        <option value={instance.id}>{label(instance)}</option>
      {/each}
    </select>
  {/if}
</div>

<style>
  .picker { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  b { font-weight: 700; }
  select {
    min-width: 0; max-width: 360px; padding: 8px 10px; background: var(--bg); color: var(--text);
    border: 1px solid var(--line); border-radius: 4px; font: inherit;
  }
  select:disabled { opacity: 0.55; }
</style>
