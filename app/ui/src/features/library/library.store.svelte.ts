import { ApiError, listInstances, type InstanceDto, type InstanceEntryDto } from '../../lib/api';
import { chooseSelection, entryId } from './selection';

/** What the store needs from the core; the real function by default, a fake in tests. */
export interface LibraryApi {
  listInstances(): Promise<InstanceEntryDto[]>;
}

type LibraryState =
  | { readonly status: 'loading' }
  | { readonly status: 'ready'; readonly entries: readonly InstanceEntryDto[] }
  | { readonly status: 'failed'; readonly error: ApiError };

/** The list of instances and which one is selected. */
export class LibraryStore {
  state = $state<LibraryState>({ status: 'loading' });
  selectedId = $state<string | null>(null);

  constructor(private readonly api: LibraryApi = { listInstances }) {}

  /** The entries to draw; empty while loading or after a failure. */
  get entries(): readonly InstanceEntryDto[] {
    return this.state.status === 'ready' ? this.state.entries : [];
  }

  /** The instances that can be read, in the order of the list (the damaged ones are left out). */
  get instances(): InstanceDto[] {
    return this.entries.flatMap((entry) => (entry.status === 'ok' ? [entry.instance] : []));
  }

  /** The selected entry, if there is one. */
  get selected(): InstanceEntryDto | undefined {
    return this.entries.find((entry) => entryId(entry) === this.selectedId);
  }

  /** Reads the list, showing the loading state. Also the retry after a failure. */
  async load(): Promise<void> {
    this.state = { status: 'loading' };
    await this.read(null);
  }

  /** Reads the list again without a loading state; `selectId` is selected when it exists. */
  async refresh(selectId: string | null = null): Promise<void> {
    await this.read(selectId);
  }

  /** Selects an entry by id. */
  select(id: string): void {
    this.selectedId = id;
  }

  private async read(preferredId: string | null): Promise<void> {
    try {
      const entries = await this.api.listInstances();
      this.state = { status: 'ready', entries };
      this.selectedId = chooseSelection(entries, this.selectedId, preferredId);
    } catch (failure) {
      const error = failure instanceof ApiError ? failure : new ApiError('app.unknown_error');
      this.state = { status: 'failed', error };
    }
  }
}
