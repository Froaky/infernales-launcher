import { ApiError, getAccount, setAccount, type AccountDto } from '../../lib/api';

/** What the store needs from the core; the real functions by default, fakes in tests. */
export interface AccountApi {
  getAccount(): Promise<AccountDto | null>;
  setAccount(name: string): Promise<AccountDto>;
}

const realApi: AccountApi = { getAccount, setAccount };

function toApiError(failure: unknown): ApiError {
  return failure instanceof ApiError ? failure : new ApiError('app.unknown_error');
}

/** The offline account and the dialog to choose it. */
export class AccountStore {
  account = $state<AccountDto | null>(null);
  isDialogOpen = $state(false);
  isSaving = $state(false);
  /** Why the last attempt to save failed, shown next to the name field. */
  saveError = $state<ApiError | null>(null);
  /** Why the saved account could not be read, if it could not. */
  loadError = $state<ApiError | null>(null);

  private afterSave: (() => void) | undefined;

  constructor(private readonly api: AccountApi = realApi) {}

  /** Reads the saved account. A failure leaves the player without an account. */
  async load(): Promise<void> {
    try {
      this.account = await this.api.getAccount();
      this.loadError = null;
    } catch (failure) {
      this.account = null;
      this.loadError = toApiError(failure);
    }
  }

  /** Adopts an account another screen just saved (the new instance screen asks for the name). */
  remember(account: AccountDto): void {
    this.account = account;
    this.loadError = null;
  }

  /** Opens the dialog; `afterSave` runs once if the player saves a name (not if they cancel). */
  openDialog(afterSave?: () => void): void {
    this.saveError = null;
    this.afterSave = afterSave;
    this.isDialogOpen = true;
  }

  /** Closes the dialog without saving. */
  closeDialog(): void {
    this.isDialogOpen = false;
    this.afterSave = undefined;
  }

  /** Saves `name`. The core validates it; its error stays in `saveError` and the dialog stays open. */
  async save(name: string): Promise<void> {
    if (this.isSaving) return;
    this.isSaving = true;
    this.saveError = null;
    try {
      this.account = await this.api.setAccount(name.trim());
    } catch (failure) {
      this.saveError = toApiError(failure);
      return;
    } finally {
      this.isSaving = false;
    }
    const proceed = this.afterSave;
    this.closeDialog();
    proceed?.();
  }
}
