import { ApiError, listVersions, type VersionDto } from '../../lib/api';

type VersionsState =
  | { status: 'loading' }
  | { status: 'ready'; versions: VersionDto[] }
  | { status: 'failed'; error: ApiError };

/** View state of the version list: loading, ready or failed. */
class VersionsStore {
  state = $state<VersionsState>({ status: 'loading' });

  /** Fetches the stable releases. Safe to call again to retry after a failure. */
  async load(): Promise<void> {
    this.state = { status: 'loading' };
    try {
      this.state = { status: 'ready', versions: await listVersions() };
    } catch (failure) {
      const error = failure instanceof ApiError ? failure : new ApiError('app.unknown_error');
      this.state = { status: 'failed', error };
    }
  }
}

/** Creates the store of the version list. */
export function createVersionsStore(): VersionsStore {
  return new VersionsStore();
}
