import {
  ApiError,
  duplicateInstance,
  openInstanceFolder,
  renameInstance,
  type InstanceDto,
  type InstanceFolderDto,
} from '../../lib/api';

/** What the store needs from the core; the real functions by default, fakes in tests. */
export interface InstanceActionsApi {
  renameInstance(instanceId: string, name: string): Promise<InstanceDto>;
  duplicateInstance(instanceId: string, name: string): Promise<InstanceDto>;
  openInstanceFolder(instanceId: string, kind: InstanceFolderDto): Promise<void>;
}

const realApi: InstanceActionsApi = { renameInstance, duplicateInstance, openInstanceFolder };

/** The dialog that is open, with the instance it is about. */
export type ActionDialog =
  | { readonly kind: 'rename'; readonly instanceId: string }
  | { readonly kind: 'duplicate'; readonly instanceId: string; readonly originalName: string }
  | { readonly kind: 'repair'; readonly instanceId: string; readonly name: string };

function toApiError(failure: unknown): ApiError {
  return failure instanceof ApiError ? failure : new ApiError('app.unknown_error');
}

/** Rename, duplicate, repair and open-folder: what the player does to an instance as a whole. */
export class InstanceActionsStore {
  dialog = $state<ActionDialog | null>(null);
  /** The name as typed in the rename and duplicate dialogs. */
  name = $state('');
  /** Copying a big world takes a while; the dialog shows it and cannot be closed meanwhile. */
  isWorking = $state(false);
  /** The error of the dialog's action, next to its name field. */
  error = $state<ApiError | null>(null);
  /** The error of the last "open folder", when the file manager could not be opened. */
  folderError = $state<ApiError | null>(null);

  /**
   * @param isBusy Whether the instance installs, repairs or has its game open.
   * @param suggestCopyName The name proposed for a copy of `name`, already translated.
   * @param onChanged Runs with the instance the core renamed or created, to refresh the list.
   * @param onRepair Starts the repair (its progress is the one of "Play").
   */
  constructor(
    private readonly isBusy: (instanceId: string) => boolean,
    private readonly suggestCopyName: (name: string) => string,
    private readonly onChanged: (instance: InstanceDto) => void,
    private readonly onRepair: (instanceId: string) => void,
    private readonly api: InstanceActionsApi = realApi,
  ) {}

  /** Opens "Rename" with the current name. A busy instance cannot be renamed. */
  openRename(instance: InstanceDto): void {
    this.open({ kind: 'rename', instanceId: instance.id }, instance.name);
  }

  /** Opens "Duplicate" proposing a name for the copy. A busy instance cannot be copied. */
  openDuplicate(instance: InstanceDto): void {
    this.open(
      { kind: 'duplicate', instanceId: instance.id, originalName: instance.name },
      this.suggestCopyName(instance.name),
    );
  }

  /** Opens the confirmation of "Repair". */
  openRepair(instance: InstanceDto): void {
    this.open({ kind: 'repair', instanceId: instance.id, name: instance.name }, '');
  }

  /** Closes the dialog without doing anything; not while a copy is running. */
  cancel(): void {
    if (this.isWorking) return;
    this.dialog = null;
  }

  /** Does what the open dialog asks. The core validates the name and says if it is busy. */
  async confirm(): Promise<void> {
    const dialog = this.dialog;
    if (!dialog || this.isWorking) return;
    if (dialog.kind === 'repair') {
      this.dialog = null;
      this.onRepair(dialog.instanceId);
      return;
    }
    this.isWorking = true;
    this.error = null;
    try {
      const instance =
        dialog.kind === 'rename'
          ? await this.api.renameInstance(dialog.instanceId, this.name)
          : await this.api.duplicateInstance(dialog.instanceId, this.name);
      this.dialog = null;
      this.onChanged(instance);
    } catch (failure) {
      this.error = toApiError(failure);
    } finally {
      this.isWorking = false;
    }
  }

  /** Shows a folder of the instance in the file manager. */
  async openFolder(instanceId: string, kind: InstanceFolderDto): Promise<void> {
    this.folderError = null;
    try {
      await this.api.openInstanceFolder(instanceId, kind);
    } catch (failure) {
      this.folderError = toApiError(failure);
    }
  }

  private open(dialog: ActionDialog, name: string): void {
    if (this.isBusy(dialog.instanceId)) return;
    this.error = null;
    this.name = name;
    this.dialog = dialog;
  }
}
