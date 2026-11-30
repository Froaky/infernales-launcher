import { ApiError, deleteInstance } from '../../lib/api';

/** What the store needs from the core; the real function by default, a fake in tests. */
export interface DeleteApi {
  deleteInstance(instanceId: string, confirmation: { readonly confirmDeletingWorlds: true }): Promise<void>;
}

/** The instance the player is about to delete. */
export interface DeleteTarget {
  readonly id: string;
  /** What to call it in the confirmation: its name, or a label for a damaged one. */
  readonly label: string;
}

/** The confirmation dialog that deletes an instance together with its worlds. */
export class DeleteInstanceStore {
  target = $state<DeleteTarget | null>(null);
  error = $state<ApiError | null>(null);
  isDeleting = $state(false);

  /**
   * @param isBlocked Whether the instance is installing or has its game open.
   * @param onDeleted Runs after the instance is gone, to refresh the list.
   */
  constructor(
    private readonly isBlocked: (instanceId: string) => boolean,
    private readonly onDeleted: () => void,
    private readonly api: DeleteApi = { deleteInstance },
  ) {}

  /** Opens the confirmation for `target`, unless the instance is busy. */
  request(target: DeleteTarget): void {
    if (this.isBlocked(target.id)) return;
    this.error = null;
    this.target = target;
  }

  /** Closes the confirmation without deleting anything. */
  cancel(): void {
    if (this.isDeleting) return;
    this.target = null;
  }

  /** Deletes the instance. This is the only place that sends `confirmDeletingWorlds: true`. */
  async confirm(): Promise<void> {
    const target = this.target;
    if (!target || this.isDeleting) return;
    if (this.isBlocked(target.id)) {
      this.error = new ApiError('game.already_running');
      return;
    }
    this.isDeleting = true;
    this.error = null;
    try {
      await this.api.deleteInstance(target.id, { confirmDeletingWorlds: true });
    } catch (failure) {
      this.error = failure instanceof ApiError ? failure : new ApiError('app.unknown_error');
      return;
    } finally {
      this.isDeleting = false;
    }
    this.target = null;
    this.onDeleted();
  }
}
