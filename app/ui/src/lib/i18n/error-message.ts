import { hasTranslation, t } from './index';

/** The shape of an error the core reports: a translation key and its placeholders. */
export interface TranslatableError {
  readonly code: string;
  readonly params: Readonly<Record<string, string>>;
}

const FALLBACK_KEY = 'app.unknown_error';

/** Errors worth offering "Retry" for: the network, a busy server or a disk that may recover. */
const RETRYABLE_CODES: ReadonlySet<string> = new Set([
  'catalog.unreachable',
  'version.unreachable',
  'version.hash_mismatch',
  'assets.unreachable',
  'assets.hash_mismatch',
  'runtime.unreachable',
  'runtime.hash_mismatch',
  'download.interrupted',
  'download.server_error',
  'download.rate_limited',
  'download.hash_mismatch',
  'download.size_mismatch',
  'loader.unreachable',
  'mods.source_unreachable',
  'mods.source_busy',
  'storage.failed',
]);

/**
 * The only place that turns an error from the core into text for the player. A code with no
 * translation shows the generic message instead of a raw key.
 */
export function errorMessage(error: TranslatableError): string {
  const code = readableCode(error);
  return t(hasTranslation(code) ? code : FALLBACK_KEY, error.params);
}

/**
 * A space is the one forbidden character the player cannot see in "(not {character})", so a
 * player name with a space gets its own message.
 */
function readableCode(error: TranslatableError): string {
  const isSpace = error.params.character !== undefined && error.params.character.trim() === '';
  return error.code === 'account.name_invalid_character' && isSpace ? 'account.name_has_space' : error.code;
}

/** Whether trying the same action again can succeed, so the error offers a retry. */
export function isRetryable(error: TranslatableError): boolean {
  return RETRYABLE_CODES.has(error.code);
}
