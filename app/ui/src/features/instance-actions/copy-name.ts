/**
 * The suggested name of a copy: `name` followed by `suffix`, shortened (the name, never the
 * suffix) so the whole fits in `maxLength` characters, the limit the core enforces.
 */
export function suggestCopyName(name: string, suffix: string, maxLength: number): string {
  const suffixLength = [...suffix].length;
  const room = Math.max(0, maxLength - suffixLength);
  const kept = [...name.trim()].slice(0, room).join('').trimEnd();
  return `${kept}${suffix}`;
}
