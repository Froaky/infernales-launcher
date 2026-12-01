// One row of the matrix: create an instance of a version with the wizard, press "Play", wait for
// the game window and the main menu, stay up for a while, press "Close game" and check the end.
import path from 'node:path';

import { labelsOf } from './app-driver.mjs';
import { sleep, waitFor } from './cdp-client.mjs';
import { describeJava, growth, measureDataFolder, newestGameLog } from './disk-usage.mjs';
import { findFatalError, findMenuEvidence, isGameWindowOf } from './game-evidence.mjs';
import { raiseGameWindow } from './game-window.mjs';
import { checkMultiplayer, prepareGameOptions } from './multiplayer.mjs';
import { captureWindow, killGames, listGameProcesses } from './windows-probe.mjs';

const POLL_MILLISECONDS = 2_000;
const MENU_TIMEOUT = 180_000;
const EXIT_TIMEOUT = 60_000;
const ACCOUNT_DIALOG_WAIT = 4_000;
const PLAYER_NAME = 'Matriz_Prueba';

// The empty library shows a button, the grid a tile whose text is "+ New instance".
const NEW_INSTANCE = [...labelsOf('library.empty_action'), ...labelsOf('library.new_instance').flatMap((label) => [label, `+ ${label}`])];

const CHOSEN_VERSION = 'dialog[open] .current b';

/** Opens the "new instance" screen and waits until it has the newest stable version chosen. */
export async function openNewInstanceScreen(session) {
  await session.click(NEW_INSTANCE);
  await waitFor(async () => Boolean(await session.textOf(CHOSEN_VERSION)), { timeout: 30_000, what: 'the first version to be chosen' });
}

/**
 * Creates an instance on the one screen that does it all: the version (changed only when it is
 * not the one already chosen), the name, the memory and, while there is no account, the player
 * name. "Create and play" also starts the game, so `startedAt` is when the run began.
 * @returns {Promise<{ id: string, name: string, startedAt: number }>}
 */
export async function createInstance(session, { version, name, memoryMb = null, playerName = PLAYER_NAME }) {
  const startedAt = Date.now();
  await openNewInstanceScreen(session);
  if ((await session.textOf(CHOSEN_VERSION)) !== version) {
    await session.click(labelsOf('new_instance.change_version'));
    await waitFor(() => session.evaluate("document.querySelectorAll('[role=option]').length > 0"), { timeout: 30_000, what: 'the list of versions' });
    await session.chooseVersion(version);
  }
  await session.type('#instance-name', name);
  if (memoryMb !== null) await session.type('#instance-memory', String(memoryMb));
  if (await session.evaluate("Boolean(document.querySelector('dialog[open] #player-name'))")) await session.type('#player-name', playerName);
  await session.click(labelsOf('new_instance.create_and_play'));
  await waitFor(async () => !(await session.evaluate("Boolean(document.querySelector('dialog[open]'))")), { timeout: 15_000, what: 'the new instance screen to close' });
  const entries = await session.invoke('list_instances');
  const created = entries.find((entry) => entry.status === 'ok' && entry.instance.name === name);
  if (!created) throw new Error(`The instance "${name}" is not in the library after creating it.`);
  return { id: created.instance.id, name, startedAt };
}

/** Presses "Play" on an instance that exists; when the app asks for a player name, types it and saves. */
export async function pressPlay(session, playerName = PLAYER_NAME) {
  await session.click(labelsOf('play.play'));
  const asked = await waitFor(() => session.evaluate("Boolean(document.querySelector('dialog[open] #player-name'))"), { timeout: ACCOUNT_DIALOG_WAIT, what: 'the account dialog', interval: 250 }).catch(() => false);
  if (!asked) return;
  await session.type('#player-name', playerName);
  await session.click(labelsOf('common.save'));
}

/**
 * How the run of this instance ended before the game window: `window`, or `failed` with the reason.
 * Only events from `since` (milliseconds since the epoch) count, so a game played earlier by the
 * same instance is not taken for this one.
 */
export async function waitForWindowOrFailure(session, { id, version, dataDir, timeout, since = 0 }) {
  return waitFor(async () => {
    const events = await session.events();
    const failure = events.finished.find((event) => event.at >= since && event.instance_id === id && event.outcome === 'failed' && event.error?.code !== 'account.missing');
    if (failure) return { kind: 'failed', reason: `${failure.error?.code ?? 'unknown'} ${JSON.stringify(failure.error?.params ?? {})}` };
    const exited = events.games.find((event) => event.at >= since && event.instance_id === id && event.state === 'exited');
    if (exited) return { kind: 'failed', reason: `the game exited before opening a window (code ${exited.exit_code})` };
    const window = (await listGameProcesses(dataDir)).find((game) => isGameWindowOf(game.title, version));
    return window ? { kind: 'window', window } : null;
  }, { timeout, interval: POLL_MILLISECONDS, what: `the window of Minecraft ${version}` });
}

/** Waits for a log line that proves the game loaded its resources; stops early on a fatal error. */
export async function waitForMenu(dataDir, id) {
  return waitFor(() => {
    const { file, text } = newestGameLog(dataDir, id);
    const fatal = findFatalError(text);
    if (fatal) return { fatal, file };
    const evidence = findMenuEvidence(text);
    return evidence ? { evidence, file } : null;
  }, { timeout: MENU_TIMEOUT, interval: POLL_MILLISECONDS, what: 'a log line that shows the main menu' });
}

function stageSeconds(events, id, startedAt) {
  const stages = Object.values(events.stages).filter((stage) => stage.instance === id);
  const starting = stages.find((stage) => stage.stage === 'starting');
  return {
    installSeconds: starting ? (starting.first - startedAt) / 1000 : null,
    downloadedBytes: stages.reduce((sum, stage) => sum + (stage.bytes_done ?? 0), 0),
    downloadedFiles: stages.reduce((sum, stage) => sum + (stage.files_done ?? 0), 0),
    stages: Object.fromEntries(stages.map((stage) => [stage.stage, { seconds: (stage.last - stage.first) / 1000, bytes: stage.bytes_done, files: stage.files_done }])),
  };
}

export async function closeGameFromTheApp(session, { id, dataDir, problems }) {
  const since = Date.now();
  await session.click(labelsOf('play.close_game'));
  const events = await waitFor(async () => {
    const current = await session.events();
    return current.games.some((event) => event.at >= since && event.instance_id === id && event.state === 'exited') ? current : null;
  }, { timeout: EXIT_TIMEOUT, interval: 500, what: 'the exit of the game' });
  const exitCode = events.games.find((event) => event.at >= since && event.instance_id === id && event.state === 'exited').exit_code;
  const stillThere = await waitFor(async () => (await listGameProcesses(dataDir)).length === 0, { timeout: EXIT_TIMEOUT, interval: 500, what: 'the java process to end' }).then(() => false, () => true);
  if (stillThere) problems.push('the java process is still running after "Close game"');
  return exitCode;
}

export async function checkBackToNormal(session, problems) {
  const message = await waitFor(() => session.textOf('.exit'), { timeout: 10_000, what: 'the message after the game closed' }).catch(() => null);
  if (message === null) problems.push('no message after the game closed');
  await session.clickWhenReady(labelsOf('play.dismiss'), 5_000).catch(() => problems.push('the notice cannot be dismissed'));
  if (!(await session.hasButton(labelsOf('play.play')))) problems.push('"Play" is not available again');
  return message;
}

/**
 * Closes the game of `instance`, writes the options of the multiplayer check and plays it again.
 * @returns {Promise<{ pid: number }>} the game that is up and has reached its menu.
 */
async function replayWithTestOptions(session, { instance, version, dataDir, installTimeout, stableSeconds, problems }) {
  await closeGameFromTheApp(session, { id: instance.id, dataDir, problems });
  await checkBackToNormal(session, problems);
  prepareGameOptions(dataDir, instance.id);
  const since = Date.now();
  await pressPlay(session);
  const outcome = await waitForWindowOrFailure(session, { id: instance.id, version, dataDir, timeout: installTimeout, since });
  if (outcome.kind === 'failed') throw new Error(outcome.reason);
  const menu = await waitForMenu(dataDir, instance.id);
  if (menu.fatal) throw new Error(`fatal error in the game log: ${menu.fatal}`);
  await sleep(stableSeconds * 1000);
  return { pid: outcome.window.pid };
}

/**
 * Plays `version` in a new instance and reports what happened. It never throws: every failure
 * becomes a problem of the result, and the game is always ended before returning.
 */
export async function runVersion(session, version, options) {
  const { dataDir, installTimeout, stableSeconds, screenshotsDir, keepInstance, multiplayer } = options;
  const result = { version, problems: [], java: null, installSeconds: null, windowSeconds: null, downloadedBytes: null, addedBytes: null, exitCode: null };
  const before = measureDataFolder(dataDir);
  let instance = null;
  try {
    instance = await createInstance(session, { version, name: `matriz ${version}` });
    const { startedAt } = instance;
    const outcome = await waitForWindowOrFailure(session, { id: instance.id, version, dataDir, timeout: installTimeout, since: startedAt });
    if (outcome.kind === 'failed') throw new Error(outcome.reason);
    result.windowSeconds = (Date.now() - startedAt) / 1000;
    result.java = describeJava(outcome.window.path);
    result.windowTitle = outcome.window.title;
    Object.assign(result, stageSeconds(await session.events(), instance.id, startedAt));

    const menu = await waitForMenu(dataDir, instance.id);
    result.logFile = menu.file;
    if (menu.fatal) throw new Error(`fatal error in the game log: ${menu.fatal}`);
    result.menuEvidence = menu.evidence;
    result.menuSeconds = (Date.now() - startedAt) / 1000;

    await sleep(stableSeconds * 1000);
    const alive = (await listGameProcesses(dataDir)).find((game) => game.pid === outcome.window.pid);
    if (!alive) throw new Error('the game stopped by itself after reaching the menu');
    result.gameMemoryMb = alive.memoryMb;
    const fatalLater = findFatalError(newestGameLog(dataDir, instance.id).text);
    if (fatalLater) result.problems.push(`fatal error after the menu: ${fatalLater}`);
    if (screenshotsDir) await raiseGameWindow(alive.pid).then(() => sleep(1_000)).catch(() => undefined);
    if (screenshotsDir) await captureWindow(alive.pid, path.join(screenshotsDir, `${version}.png`)).catch((error) => result.problems.push(`screenshot: ${error.message}`));

    if (multiplayer) {
      // "Create and play" starts the game before the options of the check can be written: play it again.
      const second = await replayWithTestOptions(session, { instance, version, dataDir, installTimeout, stableSeconds, problems: result.problems });
      result.multiplayer = await checkMultiplayer(second.pid, { version, dataDir, instanceId: instance.id, screenshotsDir, capture: captureWindow });
      result.problems.push(...result.multiplayer.problems);
    }

    result.exitCode = await closeGameFromTheApp(session, { id: instance.id, dataDir, problems: result.problems });
    result.exitMessage = await checkBackToNormal(session, result.problems);
    const { file, text } = newestGameLog(dataDir, instance.id);
    if (!file) result.problems.push('no game log in instances/<id>/logs');
    result.logIssues = text.split(/\r?\n/).filter((line) => /\b(ERROR|WARN)\b|Exception/.test(line)).slice(0, 15);
  } catch (error) {
    result.problems.push(error.message);
  } finally {
    await killGames(dataDir);
    const after = measureDataFolder(dataDir);
    result.growth = growth(before, after);
    result.addedBytes = result.growth.total;
    result.dataFolder = after;
    if (instance && !keepInstance) await removeInstance(session, result.problems);
  }
  return result;
}

/** Deletes the selected instance through the confirmation dialog, so the screen stays in step. */
async function removeInstance(session, problems) {
  try {
    await session.click(labelsOf('library.delete'));
    await session.clickWhenReady(labelsOf('delete.confirm'));
    await waitFor(async () => !(await session.evaluate("Boolean(document.querySelector('dialog[open]'))")), { timeout: 15_000, what: 'the delete dialog to close' });
  } catch (error) {
    problems.push(`the instance could not be deleted: ${error.message}`);
  }
}
