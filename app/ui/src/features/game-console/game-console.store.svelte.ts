import { getGameLog, onGameLog, type GameLogEvent, type LogLineDto, type Unlisten } from '../../lib/api';
import { appendCapped } from './game-log';

/** What the store needs from the core; the real functions by default, fakes in tests. */
export interface ConsoleApi {
  getGameLog(instanceId: string): Promise<LogLineDto[]>;
  onGameLog(handler: (event: GameLogEvent) => void): Promise<Unlisten>;
}

const NO_LINES: readonly LogLineDto[] = [];

/** The output of the games, kept per instance in memory (up to 5000 lines each). */
export class GameConsoleStore {
  // Replaced as a whole on every batch: wrapping thousands of lines in a deep proxy would cost more than it helps.
  private lines = $state.raw<Readonly<Record<string, readonly LogLineDto[]>>>({});
  private isListening = false;
  /** Lines that arrived while the saved output of an instance was being read. */
  private readonly arrivedWhileReading = new Map<string, LogLineDto[]>();

  constructor(private readonly api: ConsoleApi = { getGameLog, onGameLog }) {}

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

  private receive(instanceId: string, incoming: readonly LogLineDto[]): void {
    const waiting = this.arrivedWhileReading.get(instanceId);
    if (waiting) {
      waiting.push(...incoming);
      return;
    }
    this.lines = { ...this.lines, [instanceId]: appendCapped(this.linesOf(instanceId), incoming) };
  }
}
