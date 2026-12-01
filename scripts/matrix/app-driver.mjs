// Drives the installed desktop app like a person would: it finds buttons by the text of the
// translation files, clicks them and reads the screen. It also listens to the events of the
// core, so each stage of an installation can be timed.
import { spawn } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { createServer } from 'node:net';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import { CdpClient, sleep, waitFor } from './cdp-client.mjs';
import { closeMainWindow, killTree } from './windows-probe.mjs';

const TRANSLATIONS = path.join(path.dirname(fileURLToPath(import.meta.url)), '..', '..', 'app', 'ui', 'src', 'lib', 'i18n');
const STARTUP_TIMEOUT = 45_000;
/** Height of a row of the version list, in pixels (VersionList.svelte). */
const VERSION_ROW_HEIGHT = 44;
const EVENTS = {
  progress: 'infernales://operation-progress',
  finished: 'infernales://operation-finished',
  gameState: 'infernales://game-state',
};

/** A free TCP port on this machine. */
export function findFreePort() {
  return new Promise((resolve, reject) => {
    const server = createServer();
    server.once('error', reject);
    server.listen(0, '127.0.0.1', () => {
      const { port } = server.address();
      server.close(() => resolve(port));
    });
  });
}

/** The text of a translation key in Spanish and in English, so a click works in either language. */
export function labelsOf(key, translations = loadTranslations()) {
  const texts = Object.values(translations).map((language) => language[key]);
  if (texts.some((text) => text === undefined)) throw new Error(`Unknown translation key: ${key}`);
  return texts;
}

function loadTranslations() {
  const read = (language) => JSON.parse(readFileSync(path.join(TRANSLATIONS, `${language}.json`), 'utf8'));
  return { es: read('es'), en: read('en') };
}

// Runs in the page. It keeps, per stage, when it began and the last numbers, plus every game
// state and the end of every operation: enough to time an installation without storing 10 events a second.
const HOOK_SCRIPT = `(async () => {
  if (window.__matrix) return true;
  const state = (window.__matrix = { stages: {}, finished: [], games: [], started: Date.now() });
  const internals = window.__TAURI_INTERNALS__;
  const listen = (event, handler) => internals.invoke('plugin:event|listen', {
    event, target: { kind: 'Any' }, handler: internals.transformCallback((message) => handler(message.payload)),
  });
  await listen(${JSON.stringify(EVENTS.progress)}, (p) => {
    const stage = (state.stages[p.instance_id + ':' + p.stage] ??= { instance: p.instance_id, stage: p.stage, first: Date.now() });
    Object.assign(stage, { last: Date.now(), files_done: p.files_done, files_total: p.files_total, bytes_done: p.bytes_done, bytes_total: p.bytes_total });
  });
  await listen(${JSON.stringify(EVENTS.finished)}, (p) => state.finished.push({ ...p, at: Date.now() }));
  await listen(${JSON.stringify(EVENTS.gameState)}, (p) => state.games.push({ ...p, at: Date.now() }));
  return true;
})()`;

/** One run of the installed app, with its own data folder and debugging port. */
export class AppSession {
  #child;
  #cdp;
  clicks = 0;

  constructor(child, cdp, dataDir) {
    this.#child = child;
    this.#cdp = cdp;
    this.dataDir = dataDir;
  }

  /**
   * Opens the app with `dataDir` as its data folder and connects to its window.
   * @param {{ exe: string, dataDir: string, port: number }} options
   */
  static async start({ exe, dataDir, port }) {
    const environment = {
      ...process.env,
      INFERNALES_DATA_DIR: dataDir,
      WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}`,
    };
    const child = spawn(exe, [], { env: environment, stdio: 'ignore', windowsHide: false });
    const exited = new Promise((_, reject) => child.once('exit', (code) => reject(new Error(`The app exited early (code ${code}).`))));
    const cdp = await Promise.race([CdpClient.connect(port, STARTUP_TIMEOUT), exited]);
    const session = new AppSession(child, cdp, dataDir);
    await session.waitForText(labelsOf('nav.library')[0], 15_000);
    await session.#cdp.evaluate(HOOK_SCRIPT);
    return session;
  }

  /** The process id of the app. */
  get pid() {
    return this.#child.pid;
  }

  /** Whether the window of the app is still connected. */
  get isOpen() {
    return this.#cdp.isOpen && this.#child.exitCode === null;
  }

  /** Runs a script in the page. */
  evaluate(expression) {
    return this.#cdp.evaluate(expression);
  }

  /** Everything the page shows, as text. */
  text() {
    return this.evaluate('document.body.innerText');
  }

  /** Waits until the page shows `fragment`. */
  waitForText(fragment, timeout) {
    return waitFor(async () => (await this.text()).includes(fragment), { timeout, what: `the text "${fragment}"` });
  }

  /** The events the core sent since the page was hooked. */
  events() {
    return this.evaluate('JSON.parse(JSON.stringify(window.__matrix))');
  }

  /** Calls a command of the core directly, for reading state the screen does not show. */
  invoke(command, args = {}) {
    return this.evaluate(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`);
  }

  /**
   * Clicks the enabled button whose text is any of `labels`, inside the open dialog if there is
   * one (the rest of the page is blocked behind it). Counts as one click of the person.
   * @param {string[]} labels
   */
  async click(labels) {
    const clicked = await this.evaluate(`(() => {
      const wanted = ${JSON.stringify(labels)};
      const scope = document.querySelector('dialog[open]') ?? document;
      const visible = (el) => el.offsetParent !== null || el.getClientRects().length > 0;
      const button = [...scope.querySelectorAll('button')]
        .find((el) => visible(el) && !el.disabled && wanted.includes(el.innerText.replace(/\\s+/g, ' ').trim()));
      if (!button) return false;
      button.click();
      return true;
    })()`);
    if (!clicked) throw new Error(`No enabled button "${labels[0]}" on screen.`);
    this.clicks += 1;
  }

  /** Waits until an enabled button with one of `labels` exists, then clicks it. */
  async clickWhenReady(labels, timeout = 10_000) {
    await waitFor(() => this.hasButton(labels), { timeout, what: `the button "${labels[0]}"` });
    await this.click(labels);
  }

  /** Whether an enabled button with one of `labels` is on screen. */
  hasButton(labels) {
    return this.evaluate(`(() => {
      const wanted = ${JSON.stringify(labels)};
      const scope = document.querySelector('dialog[open]') ?? document;
      return [...scope.querySelectorAll('button')].some((el) => el.offsetParent !== null && !el.disabled && wanted.includes(el.innerText.replace(/\\s+/g, ' ').trim()));
    })()`);
  }

  /**
   * Picks a stable version in the list of the new-instance dialog: scrolls the virtual list to it
   * and clicks its row, which counts as one click.
   */
  async chooseVersion(id) {
    const versions = await this.invoke('list_versions', { kinds: ['release'] });
    const index = versions.findIndex((version) => version.id === id);
    if (index < 0) throw new Error(`Version ${id} is not in the list of stable versions.`);
    const rowId = JSON.stringify(`version-${id}`);
    await this.evaluate(`document.querySelector('[role=listbox]').scrollTop = ${index * VERSION_ROW_HEIGHT}`);
    await waitFor(() => this.evaluate(`Boolean(document.getElementById(${rowId}))`), { timeout: 5_000, what: `the row of ${id}` });
    await this.evaluate(`document.getElementById(${rowId}).click()`);
    this.clicks += 1;
  }

  /** Selects the instance called `name` in the library grid, like clicking its poster. */
  async selectInstance(name) {
    const clicked = await this.evaluate(`(() => {
      const poster = [...document.querySelectorAll('button.poster')].find((el) => el.querySelector('b')?.innerText === ${JSON.stringify(name)});
      poster?.click();
      return Boolean(poster);
    })()`);
    if (!clicked) throw new Error(`No instance "${name}" in the library.`);
    this.clicks += 1;
  }

  /** Replaces the value of the text field `selector` the way typing does. Not a click. */
  async type(selector, value) {
    const done = await this.evaluate(`(() => {
      const input = document.querySelector(${JSON.stringify(selector)});
      if (!input) return false;
      input.focus();
      input.value = ${JSON.stringify(value)};
      input.dispatchEvent(new Event('input', { bubbles: true }));
      return true;
    })()`);
    if (!done) throw new Error(`No field ${selector} on screen.`);
  }

  /** The text of the first element matching `selector`, or `null`. */
  textOf(selector) {
    return this.evaluate(`document.querySelector(${JSON.stringify(selector)})?.innerText ?? null`);
  }

  /** Closes the window like the X button does; the process may stay if a game is open. */
  async closeWindow() {
    await closeMainWindow(this.#child.pid);
  }

  /** Waits for the process of the app to end. */
  async waitForExit(timeout) {
    await waitFor(() => this.#child.exitCode !== null, { timeout, what: 'the app to exit' });
  }

  /** Ends the app and what it started. */
  async stop() {
    try {
      this.#cdp.close();
    } catch {
      // Already closed: the window went away first.
    }
    if (this.#child.exitCode === null) await killTree(this.#child.pid);
    await sleep(500);
  }
}
