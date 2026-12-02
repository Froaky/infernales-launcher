import { ApiError, correctHardware, detectHardware, type HardwareDto, type HardwareReportDto } from '../../lib/api';
import { draftText, withCorrection, type HardwareField } from './hardware-draft';

/** What the store needs from the core; the real functions by default, fakes in tests. */
export interface HardwareApi {
  detectHardware(): Promise<HardwareReportDto>;
  correctHardware(correction: HardwareDto): Promise<HardwareReportDto>;
}

const realApi: HardwareApi = { detectHardware, correctHardware };

/** The computer: not read yet, being read, known or failed. */
export type HardwareState =
  | { readonly status: 'idle' }
  | { readonly status: 'loading' }
  | { readonly status: 'ready'; readonly report: HardwareReportDto }
  | { readonly status: 'failed'; readonly error: ApiError };

function toApiError(failure: unknown): ApiError {
  return failure instanceof ApiError ? failure : new ApiError('app.unknown_error');
}

/**
 * The computer as the core read it and as the player corrected it. Nothing is read until the
 * screen asks (`load`); a correction replaces the whole list of corrections in the core, so the
 * store always sends the ones it already has with the one being edited.
 */
export class HardwareStore {
  state = $state.raw<HardwareState>({ status: 'idle' });
  /** The part whose text box is open, or `null`. */
  editing = $state<HardwareField | null>(null);
  text = $state('');
  error = $state.raw<ApiError | null>(null);
  isSaving = $state(false);

  /** @param onChanged Runs after a correction was saved, so what depends on the computer is calculated again. */
  constructor(
    private readonly onChanged: () => void = () => {},
    private readonly api: HardwareApi = realApi,
  ) {}

  /** The report once it is known. */
  get report(): HardwareReportDto | null {
    return this.state.status === 'ready' ? this.state.report : null;
  }

  /** Reads the computer the first time; asking again after a failure is the retry. */
  async load(): Promise<void> {
    if (this.state.status === 'ready' || this.state.status === 'loading') return;
    this.state = { status: 'loading' };
    try {
      this.state = { status: 'ready', report: await this.api.detectHardware() };
    } catch (failure) {
      this.state = { status: 'failed', error: toApiError(failure) };
    }
  }

  /** Opens the text box of `field`, starting from what the computer is taken to have. */
  startEdit(field: HardwareField): void {
    const report = this.report;
    if (report === null || this.isSaving) return;
    this.editing = field;
    this.text = draftText(report.effective, field);
    this.error = null;
  }

  /** Closes the text box without saving. */
  cancelEdit(): void {
    if (this.isSaving) return;
    this.editing = null;
    this.error = null;
  }

  /** Types in the open text box. */
  setText(text: string): void {
    this.text = text;
    this.error = null;
  }

  /** Saves what is typed. An empty text goes back to the detected value. */
  async save(): Promise<void> {
    const report = this.report;
    const field = this.editing;
    if (report === null || field === null || this.isSaving) return;
    await this.send(report, field, this.text);
  }

  /** Goes back to the detected value of `field`, as saving an empty text does. */
  async useDetected(field: HardwareField): Promise<void> {
    const report = this.report;
    if (report === null || this.isSaving) return;
    this.editing = field;
    await this.send(report, field, '');
  }

  private async send(report: HardwareReportDto, field: HardwareField, text: string): Promise<void> {
    const draft = withCorrection(report.corrections, field, text);
    if (!draft.ok) {
      this.error = new ApiError(draft.code, { example: draft.example });
      return;
    }
    this.isSaving = true;
    this.error = null;
    try {
      this.state = { status: 'ready', report: await this.api.correctHardware(draft.correction) };
      this.editing = null;
      this.onChanged();
    } catch (failure) {
      this.error = toApiError(failure);
    } finally {
      this.isSaving = false;
    }
  }
}
