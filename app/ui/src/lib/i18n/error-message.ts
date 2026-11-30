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
  'storage.failed',
]);

/**
 * The only place that turns an error from the core into text for the player. A code with no
 * translation shows the generic message instead of a raw key.
 */
export function errorMessage(error: TranslatableError): string {
  return t(hasTranslation(error.code) ? error.code : FALLBACK_KEY, error.params);
}

/** Whether trying the same action again can succeed, so the error offers a retry. */
export function isRetryable(error: TranslatableError): boolean {
  return RETRYABLE_CODES.has(error.code);
}
