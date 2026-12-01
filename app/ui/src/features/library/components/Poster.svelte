<script lang="ts">
  import { t } from '../../../lib/i18n';
  import type { InstanceEntryDto } from '../../../lib/api';
  import { entryId, posterColorNumber } from '../selection';

  interface Props {
    entry: InstanceEntryDto;
    isSelected: boolean;
    /** How many mods the instance has; `undefined` when it has no loader or was not read. */
    modCount?: number;
    onselect: (id: string) => void;
  }

  let { entry, isSelected, modCount, onselect }: Props = $props();

  const id = $derived(entryId(entry));
  const title = $derived(entry.status === 'ok' ? entry.instance.name : t('library.broken_title'));
  const subtitle = $derived(
    entry.status !== 'ok'
      ? id
      : [
          entry.instance.version,
          t(`library.loader.${entry.instance.loader}`),
          modCount === undefined ? null : t(modCount === 1 ? 'library.mods_count_one' : 'library.mods_count_other', { count: modCount }),
        ]
          .filter((part) => part !== null)
          .join(' · '),
  );
  const letter = $derived([...title][0]?.toUpperCase() ?? '?');
</script>

<button
  type="button"
  class={['poster', entry.status === 'broken' && 'poster--broken']}
  style:--c={`var(--poster-${posterColorNumber(id)})`}
  aria-pressed={isSelected}
  onclick={() => onselect(id)}
>
  <span class="big" aria-hidden="true">{letter}</span>
  <span class="cap"><b>{title}</b><span>{subtitle}</span></span>
</button>

<style>
  .poster {
    position: relative; width: 100%; aspect-ratio: 4 / 5; border: 0; border-radius: 8px; overflow: hidden;
    text-align: left; padding: 0; color: var(--lana); background: var(--c); cursor: pointer;
  }
  .poster::before {
    content: ''; position: absolute; inset: 0 0 auto 0; height: 8px;
    background: linear-gradient(to bottom, var(--carbon) 0 3px, var(--lana) 3px 4px, var(--carbon) 4px 8px);
  }
  .big {
    position: absolute; right: -6px; top: 6px; font-family: var(--f-display); font-weight: 900;
    font-size: 190px; line-height: 0.85; opacity: 0.22;
  }
  .cap {
    position: absolute; inset: auto 0 0 0; padding: 40px 14px 14px;
    background: linear-gradient(to top, var(--shade-strong), transparent);
  }
  .cap b { display: block; font-family: var(--f-display); font-weight: 900; font-size: 32px; line-height: 0.95; overflow-wrap: anywhere; }
  .cap span { font-size: 13px; }
  .poster[aria-pressed='true'] { outline: 3px solid var(--lana); outline-offset: 3px; }
  .poster:hover { filter: brightness(1.08); }
  .poster--broken { background: var(--s2); border: 2px dashed var(--poncho-hi); }
  .poster--broken::before { display: none; }
</style>
