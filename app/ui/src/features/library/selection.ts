import type { InstanceEntryDto } from '../../lib/api';

const POSTER_COLOR_COUNT = 8;
const FNV_OFFSET = 2_166_136_261;
const FNV_PRIME = 16_777_619;

/** The identifier of an entry, whether it can be read or is damaged. */
export function entryId(entry: InstanceEntryDto): string {
  return entry.status === 'ok' ? entry.instance.id : entry.id;
}

/**
 * Which entry is selected after the list changed: the one asked for, else the one that was
 * selected, else the first one. `null` when the list is empty.
 */
export function chooseSelection(
  entries: readonly InstanceEntryDto[],
  previousId: string | null,
  preferredId: string | null = null,
): string | null {
  const ids = new Set(entries.map(entryId));
  if (preferredId !== null && ids.has(preferredId)) return preferredId;
  if (previousId !== null && ids.has(previousId)) return previousId;
  const first = entries[0];
  return first ? entryId(first) : null;
}

/** The poster colour (1 to 8, see `--poster-N` in `tokens.css`) of an instance: stable per id. */
export function posterColorNumber(id: string): number {
  let hash = FNV_OFFSET;
  for (const character of id) {
    hash = Math.imul(hash ^ (character.codePointAt(0) ?? 0), FNV_PRIME) >>> 0;
  }
  return (hash % POSTER_COLOR_COUNT) + 1;
}
