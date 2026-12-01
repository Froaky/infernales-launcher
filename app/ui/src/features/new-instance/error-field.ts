/** The part of the form an error from the core belongs to. */
export type ErrorField = 'name' | 'player' | 'memory' | 'version' | 'loader' | 'general';

/** Which field of the form shows an error, from its code. Anything unrecognised is general. */
export function errorField(code: string): ErrorField {
  if (code.startsWith('instance.name_')) return 'name';
  if (code === 'instance.invalid_memory' || code === 'instance.memory_above_computer') return 'memory';
  if (code.startsWith('account.')) return 'player';
  if (code.startsWith('version.')) return 'version';
  if (code.startsWith('loader.')) return 'loader';
  return 'general';
}
