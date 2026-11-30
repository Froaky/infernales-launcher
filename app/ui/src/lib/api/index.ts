/**
 * The only module that talks to the Rust core. Everything else imports from here.
 * Types come from `./generated` (created by ts-rs; never edited by hand).
 */
import { invoke } from '@tauri-apps/api/core';

import type { UiError } from './generated/UiError';
import type { VersionDto } from './generated/VersionDto';
import type { VersionKindDto } from './generated/VersionKindDto';

export type { UiError, VersionDto, VersionKindDto };

/** A failed command. `code` is a translation key and `params` fill its placeholders. */
export class ApiError extends Error {
  readonly code: string;
  readonly params: Readonly<Record<string, string>>;

  constructor(code: string, params: Readonly<Record<string, string>> = {}) {
    super(code);
    this.code = code;
    this.params = params;
  }
}

const UNKNOWN_ERROR_CODE = 'app.unknown_error';

function isUiError(value: unknown): value is UiError {
  return (
    typeof value === 'object' &&
    value !== null &&
    'code' in value &&
    typeof value.code === 'string' &&
    'params' in value
  );
}

function toApiError(failure: unknown): ApiError {
  return isUiError(failure)
    ? new ApiError(failure.code, failure.params)
    : new ApiError(UNKNOWN_ERROR_CODE);
}

/**
 * Lists the installable Minecraft versions, newest first.
 * @param kinds Release channels to include; only stable releases when omitted.
 * @throws {ApiError} When the version catalog cannot be read.
 */
export async function listVersions(kinds?: readonly VersionKindDto[]): Promise<VersionDto[]> {
  try {
    return await invoke<VersionDto[]>('list_versions', { kinds: kinds ?? null });
  } catch (failure) {
    throw toApiError(failure);
  }
}
