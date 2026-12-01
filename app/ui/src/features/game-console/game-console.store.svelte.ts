import {
  ApiError,
  getGameLog,
  onGameLog,
  openInstanceFolder,
  type GameLogEvent,
  type InstanceFolderDto,
  type LogLineDto,
  type Unlisten,
} from '../../lib/api';
import { copyText } from './clipboard';
import { appendCapped, linesToText } from './game-log';

/** What the store needs from the core; the real functions by default, fakes in tests. */
export interface ConsoleApi {
  getGameLog(instanceId: string): Promise<LogLineDto[]>;
  onGameLog(handler: (event: GameLogEvent) => void): Promise<Unlisten>;
  openInstanceFolder(instanceId: string, kind: InstanceFolderDto): Promise<void>;
}

const NO_LINES: readonly LogLineDto[] = [];

/** The output of the games, kept per instance in memory (up to 5000 lines each). */
export class GameConsoleStore {
  // Replaced as a whole on every batch: wrapping thousands of lines in a deep proxy would cost more than it helps.
  private lines = $state.raw<Readonly<Record<string, readonly LogLineDto[]>>>({});
  private isListening = false;
  /** Lines that arrived while the saved output of an instance was being read. */
  private readonly arrivedWhileReading = new Map<string, LogLineDto[]>();
  /** Why the logs folder could not be opened, until the next try. */
  openError = $state<ApiError | null>(null);

  /** @param copy Puts text on the clipboard and says whether it worked. */
  constructor(
    private readonly api: ConsoleApi = { getGameLog, onGameLog, openInstanceFolder },
    private readonly copy: (text: string) => Promise<boolean> = copyText,
  ) {}

  /** The lines of `instanceId`, oldest first. */
  linesOf(instanceId: string): readonly LogLineDto[] {
    return this.lines[instanceId] ?? NO_LINES;
  }

  /** Starts listening to the output of the games. Safe to call more than once. */
  async start(): Promise<void> {
    if (this.isListening) return;
    this.isListening = true;
    await this.api.onGameLog((event) => this.receive(event.instance_id, event.lines));
  }

  /** Fills the console of `instanceId` from what the core kept, then keeps following live. */
  async restore(instanceId: string): Promise<void> {
    this.arrivedWhileReading.set(instanceId, []);
    let saved: readonly LogLineDto[] = this.linesOf(instanceId);
    try {
      saved = await this.api.getGameLog(instanceId);
    } catch {
      // Nothing saved to show: the live lines already in memory stay.
    }
    const late = this.arrivedWhileReading.get(instanceId) ?? [];
    this.arrivedWhileReading.delete(instanceId);
    this.lines = { ...this.lines, [instanceId]: appendCapped(saved, late) };
  }

  /**
   * Copies every line of `instanceId` to the clipboard. Call it straight from a click: the
   * clipboard needs the user gesture.
   * @returns Whether it was copied.
   */
  copyLog(instanceId: string): Promise<boolean> {
    return this.copy(linesToText(this.linesOf(instanceId)));
  }

  /** Shows the logs folder of `instanceId` (one file per play, kept on disk) in the file manager. */
  async openLogsFolder(instanceId: string): Promise<void> {
    this.openError = null;
    try {
      await this.api.openInstanceFolder(instanceId, 'logs');
    } catch (failure) {
      this.openError = failure instanceof ApiError ? failure : new ApiError('app.unknown_error');
    }
  }

  private receive(instanceId: string, incoming: readonly LogLineDto[]): void {
    const waiting = this.arrivedWhileReading.get(instanceId);
    if (waiting) {
      waiting.push(...incoming);
      return;
    }
    this.lines = { ...this.lines, [instanceId]: appendCapped(this.linesOf(instanceId), incoming) };
  }
}
