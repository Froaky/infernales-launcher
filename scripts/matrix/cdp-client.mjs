// A minimal Chrome DevTools Protocol client for the WebView2 of the desktop app.
// It only needs Node's own `fetch` and `WebSocket`, so the matrix script adds no dependency.

const POLL_MILLISECONDS = 250;

/** Waits `milliseconds`. */
export function sleep(milliseconds) {
  return new Promise((resolve) => setTimeout(resolve, milliseconds));
}

/**
 * Polls `condition` until it returns something truthy and returns that value.
 * @param {() => Promise<unknown> | unknown} condition
 * @param {{ timeout: number, what: string, interval?: number }} options
 */
export async function waitFor(condition, { timeout, what, interval = POLL_MILLISECONDS }) {
  const deadline = Date.now() + timeout;
  for (;;) {
    const value = await condition();
    if (value) return value;
    if (Date.now() > deadline) throw new Error(`Timed out after ${timeout} ms waiting for: ${what}`);
    await sleep(interval);
  }
}

/** One connection to one page of the app. */
export class CdpClient {
  #socket;
  #nextId = 1;
  #pending = new Map();

  constructor(socket) {
    this.#socket = socket;
    socket.addEventListener('message', (message) => this.#receive(String(message.data)));
    socket.addEventListener('close', () => this.#rejectAll(new Error('The page closed the connection.')));
  }

  /**
   * Connects to the first page the debugging port lists.
   * @param {number} port
   * @param {number} timeout milliseconds to wait for the page to exist
   */
  static async connect(port, timeout) {
    const url = await waitFor(() => firstPageSocketUrl(port), { timeout, what: `a page on debugging port ${port}` });
    const socket = new WebSocket(url);
    await new Promise((resolve, reject) => {
      socket.addEventListener('open', resolve, { once: true });
      socket.addEventListener('error', () => reject(new Error(`Could not connect to ${url}`)), { once: true });
    });
    return new CdpClient(socket);
  }

  /** Whether the connection is still open. */
  get isOpen() {
    return this.#socket.readyState === WebSocket.OPEN;
  }

  /** Runs `expression` in the page and returns its value (promises are awaited). */
  async evaluate(expression) {
    const { result, exceptionDetails } = await this.#send('Runtime.evaluate', {
      expression,
      awaitPromise: true,
      returnByValue: true,
    });
    if (exceptionDetails) {
      throw new Error(`Page script failed: ${exceptionDetails.exception?.description ?? exceptionDetails.text}`);
    }
    return result.value;
  }

  /** Closes the connection. */
  close() {
    this.#socket.close();
  }

  #send(method, params) {
    return new Promise((resolve, reject) => {
      const id = this.#nextId++;
      this.#pending.set(id, { resolve, reject });
      this.#socket.send(JSON.stringify({ id, method, params }));
    });
  }

  #receive(text) {
    const message = JSON.parse(text);
    const waiting = this.#pending.get(message.id);
    if (!waiting) return;
    this.#pending.delete(message.id);
    if (message.error) waiting.reject(new Error(message.error.message));
    else waiting.resolve(message.result);
  }

  #rejectAll(error) {
    for (const waiting of this.#pending.values()) waiting.reject(error);
    this.#pending.clear();
  }
}

async function firstPageSocketUrl(port) {
  try {
    const response = await fetch(`http://127.0.0.1:${port}/json`);
    const targets = await response.json();
    return targets.find((target) => target.type === 'page')?.webSocketDebuggerUrl ?? null;
  } catch {
    return null;
  }
}
