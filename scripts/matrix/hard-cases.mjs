// The hard cases of a first public version, each one on a data folder of its own: a path with
// spaces and accents, cancelling and resuming, repairing damaged files, extreme memory, bad
// player names, closing the launcher with the game open, and two games of one version.
import { createHash } from 'node:crypto';
import { closeSync, mkdirSync, mkdtempSync, openSync, readdirSync, readFileSync, readSync, rmSync, statSync, writeSync } from 'node:fs';
import path from 'node:path';

import { AppSession, findFreePort, labelsOf } from './app-driver.mjs';
import { sleep, waitFor } from './cdp-client.mjs';
import { measureDataFolder, newestGameLog } from './disk-usage.mjs';
import { findMenuEvidence, isGameWindowOf } from './game-evidence.mjs';
import {
  closeGameFromTheApp, createInstance, pressPlay, runVersion, waitForMenu, waitForWindowOrFailure,
} from './run-version.mjs';
import { isRunning, killGames, listGameProcesses, pressCloseButton } from './windows-probe.mjs';

const MINUTE = 60_000;
const QUICK_VERSION = '1.12.2';
const SPACES_AND_ACCENTS = 'prueba ñandú';

/** What one case found: notes for the report and the problems that make it fail. */
class CaseReport {
  notes = [];
  problems = [];
  constructor(name) {
    this.name = name;
  }
  note(text) {
    this.notes.push(text);
    console.log(`   · ${text}`);
  }
  expect(condition, problem) {
    if (!condition) {
      this.problems.push(problem);
      console.log(`   ✗ ${problem}`);
    }
  }
}

/** Opens the app on a new data folder, runs `body`, and removes everything it made. */
async function withApp(context, report, body) {
  const dataDir = mkdtempSync(path.join(context.workDir, 'infernales-caso-'));
  let session = null;
  try {
    session = await AppSession.start({ exe: context.exe, dataDir, port: await findFreePort() });
    await body(session, dataDir);
  } catch (error) {
    report.expect(false, `the case stopped: ${error.message}`);
  } finally {
    await killGames(dataDir);
    await session?.stop();
    rmSync(dataDir, { recursive: true, force: true });
  }
}

function filesUnder(folder, keep) {
  const found = [];
  for (const entry of readdirSync(folder, { withFileTypes: true })) {
    const child = path.join(folder, entry.name);
    if (entry.isDirectory()) found.push(...filesUnder(child, keep));
    else if (keep(child)) found.push(child);
  }
  return found;
}

const sha1 = (file) => createHash('sha1').update(readFileSync(file)).digest('hex');

/** Changes one byte in the middle of `file` without changing its size. */
function damage(file) {
  const handle = openSync(file, 'r+');
  try {
    const at = Math.floor(statSync(file).size / 2);
    const byte = Buffer.alloc(1);
    readSync(handle, byte, 0, 1, at);
    byte[0] ^= 0xff;
    writeSync(handle, byte, 0, 1, at);
  } finally {
    closeSync(handle);
  }
}

/** Presses play on the selected instance and waits for its window and menu. Returns the window. */
async function playUntilMenu(session, { instance, version, dataDir, report, playerName }) {
  const since = Date.now();
  await pressPlay(session, playerName);
  const outcome = await waitForWindowOrFailure(session, { id: instance.id, version, dataDir, timeout: 20 * MINUTE, since });
  if (outcome.kind === 'failed') {
    report.expect(false, `${version} did not open: ${outcome.reason}`);
    return null;
  }
  const menu = await waitForMenu(dataDir, instance.id);
  report.expect(!menu.fatal, `${version}: fatal error in the log: ${menu.fatal}`);
  return outcome.window;
}

async function closeAndCheck(session, { instance, dataDir, report }) {
  const exitCode = await closeGameFromTheApp(session, { id: instance.id, dataDir, problems: report.problems });
  await session.clickWhenReady(labelsOf('play.dismiss'), 5_000).catch(() => undefined);
  return exitCode;
}

// --- the cases ---------------------------------------------------------------------------------

async function pathWithSpacesAndAccents(context, report) {
  const parent = path.join(context.workDir, SPACES_AND_ACCENTS);
  mkdirSync(parent, { recursive: true });
  try {
    await withApp({ ...context, workDir: parent }, report, async (session, dataDir) => {
      report.expect(dataDir.includes(SPACES_AND_ACCENTS), 'the data folder does not have spaces and accents');
      for (const version of ['1.8.9', '1.16.5']) {
        const result = await runVersion(session, version, { dataDir, installTimeout: 20 * MINUTE, stableSeconds: 5, screenshotsDir: null, keepInstance: false });
        report.expect(result.problems.length === 0, `${version} in "${SPACES_AND_ACCENTS}": ${result.problems.join('; ')}`);
        report.note(`${version} played from "${SPACES_AND_ACCENTS}" (${result.windowTitle ?? 'no window'})`);
      }
    });
  } finally {
    rmSync(parent, { recursive: true, force: true });
  }
}

async function cancelAndResume(context, report) {
  await withApp(context, report, async (session, dataDir) => {
    const instance = await createInstance(session, { version: QUICK_VERSION, name: 'cancelar' });
    await pressPlay(session);
    const reached = (events) => Object.values(events.stages).some((stage) => stage.stage === 'downloading_version' && stage.bytes_done > 25 * 1024 ** 2);
    await waitFor(async () => reached(await session.events()), { timeout: 5 * MINUTE, interval: 100, what: '25 MB downloaded' });
    await session.click(labelsOf('common.cancel'));
    await waitFor(async () => (await session.events()).finished.some((event) => event.outcome === 'cancelled'), { timeout: 60_000, what: 'the cancelled operation' });
    await sleep(500);
    const leftovers = filesUnder(dataDir, (file) => file.endsWith('.part'));
    report.expect(leftovers.length === 0, `${leftovers.length} ".part" files stayed after cancelling`);
    const onDisk = measureDataFolder(dataDir).total;
    report.note(`cancelled with ${(onDisk / 1024 ** 2).toFixed(0)} MB on disk and no .part files`);
    report.expect(await session.hasButton(labelsOf('play.play')) || await session.hasButton(labelsOf('play.dismiss')), 'the screen did not come back to "Play" after cancelling');

    await session.click(await session.hasButton(labelsOf('play.dismiss')) ? labelsOf('play.dismiss') : labelsOf('play.play')).catch(() => undefined);
    if (await session.hasButton(labelsOf('play.play'))) await session.click(labelsOf('play.play'));
    const outcome = await waitForWindowOrFailure(session, { id: instance.id, version: QUICK_VERSION, dataDir, timeout: 10 * MINUTE });
    report.expect(outcome.kind === 'window', `resuming failed: ${outcome.reason ?? ''}`);
    const stage = Object.values(await session.events().then((events) => events.stages)).find((item) => item.stage === 'downloading_version');
    report.note(`second run reported ${stage.files_done}/${stage.files_total} files, ${(stage.bytes_done / 1024 ** 2).toFixed(0)}/${(stage.bytes_total / 1024 ** 2).toFixed(0)} MB`);
    report.expect(filesUnder(dataDir, (file) => file.endsWith('.part')).length === 0, 'a ".part" file stayed after resuming');
    await waitForMenu(dataDir, instance.id);
    await closeAndCheck(session, { instance, dataDir, report });
  });
}

async function repairDamagedFiles(context, report) {
  await withApp(context, report, async (session, dataDir) => {
    const first = await runVersion(session, QUICK_VERSION, { dataDir, installTimeout: 20 * MINUTE, stableSeconds: 3, screenshotsDir: null, keepInstance: true });
    report.expect(first.problems.length === 0, `the first run failed: ${first.problems.join('; ')}`);
    const shared = path.join(dataDir, 'shared');
    const targets = [
      path.join(shared, 'versions', QUICK_VERSION, `${QUICK_VERSION}.jar`),
      filesUnder(path.join(shared, 'libraries'), (file) => file.endsWith('.jar'))[0],
      filesUnder(path.join(shared, 'assets', 'objects'), () => true)[0],
      filesUnder(path.join(shared, 'runtimes'), (file) => file.endsWith('.dll'))[0],
    ];
    const hashes = targets.map(sha1);
    targets.forEach(damage);
    report.expect(targets.every((file, index) => sha1(file) !== hashes[index]), 'the test could not damage the files');
    await session.selectInstance(`matriz ${QUICK_VERSION}`);
    await session.click(labelsOf('instance_actions.repair'));
    await session.clickWhenReady(labelsOf('instance_actions.repair_confirm'));
    await waitFor(async () => (await session.text()).includes(labelsOf('play.repaired')[0]) || (await session.text()).includes(labelsOf('play.repaired')[1]), { timeout: 10 * MINUTE, what: 'the repair to finish' });
    targets.forEach((file, index) => report.expect(sha1(file) === hashes[index], `repair left ${path.relative(shared, file)} damaged`));
    report.note(`repaired ${targets.length} damaged files (client, library, asset, Java) back to their original hashes`);
    const instance = (await session.invoke('list_instances')).find((entry) => entry.status === 'ok').instance;
    await session.click(labelsOf('play.dismiss'));
    await playUntilMenu(session, { instance, version: QUICK_VERSION, dataDir, report });
    await closeAndCheck(session, { instance, dataDir, report });
  });
}

async function openWizardOnMemoryStep(session) {
  await session.click(labelsOf('library.empty_action').concat(labelsOf('library.new_instance').map((label) => `+ ${label}`)));
  await session.clickWhenReady(labelsOf('common.next'));
  await waitFor(() => session.evaluate("document.querySelectorAll('[role=option]').length > 0"), { timeout: 30_000, what: 'versions' });
  await session.click(labelsOf('common.next'));
}

async function memoryLimits(context, report) {
  await withApp(context, report, async (session, dataDir) => {
    const limits = await session.invoke('instance_limits');
    report.note(`this computer: ${limits.total_memory_mb} MB of RAM, allowed ${limits.min_memory_mb}-${limits.max_memory_mb} MB, recommended ${limits.recommended_memory_mb} MB`);
    await openWizardOnMemoryStep(session);
    for (const text of ['64', String(limits.max_memory_mb + 1), 'mucha']) {
      await session.type('#instance-memory', text);
      await session.click(labelsOf('new_instance.create'));
      await sleep(400);
      const hint = await session.textOf('#instance-memory-hint');
      report.note(`memory "${text}" -> "${hint}"`);
      report.expect(Boolean(hint) && !/[a-z_]+\.[a-z_]+/.test(hint) && /\d/.test(hint), `the message for memory "${text}" is not clear: "${hint}"`);
    }
    await session.evaluate("document.querySelector('dialog[open]').close()");
    for (const memoryMb of [512, Math.min(limits.max_memory_mb, 16_384)]) {
      const name = `memoria ${memoryMb}`;
      const instance = await createInstance(session, { version: QUICK_VERSION, name, memoryMb });
      const window = await playUntilMenu(session, { instance, version: QUICK_VERSION, dataDir, report });
      const log = newestGameLog(dataDir, instance.id).text;
      report.expect(log.split('\n').slice(0, 3).join(' ').includes(String(memoryMb)), `the first lines of the log do not show ${memoryMb} MB`);
      await sleep(5_000);
      const alive = (await listGameProcesses(dataDir)).some((game) => game.pid === window?.pid);
      report.note(`${memoryMb} MB: window ${window?.title ?? 'none'}, alive after 5 s: ${alive}, menu line: ${findMenuEvidence(log) !== null}`);
      report.expect(alive, `the game with ${memoryMb} MB stopped`);
      await closeAndCheck(session, { instance, dataDir, report });
      await session.click(labelsOf('library.delete'));
      await session.clickWhenReady(labelsOf('delete.confirm'));
      await waitFor(async () => !(await session.evaluate("Boolean(document.querySelector('dialog[open]'))")), { timeout: 10_000, what: 'dialog' });
    }
  });
}

async function playerNames(context, report) {
  await withApp(context, report, async (session, dataDir) => {
    const instance = await createInstance(session, { version: QUICK_VERSION, name: 'nombres' });
    await session.click(labelsOf('play.play'));
    await waitFor(() => session.evaluate("Boolean(document.querySelector('dialog[open] #player-name'))"), { timeout: 10_000, what: 'the account dialog' });
    const invalid = ['', 'ab', 'Mateo Prueba', 'ñandú', 'a'.repeat(17), 'Steve-99', 'x<y>'];
    for (const name of invalid) {
      await session.type('#player-name', name);
      await session.click(labelsOf('common.save'));
      await sleep(300);
      const hint = await session.textOf('#player-name-hint');
      const stillOpen = await session.evaluate("Boolean(document.querySelector('dialog[open] #player-name'))");
      report.note(`name "${name}" -> ${stillOpen ? 'rejected' : 'ACCEPTED'}: "${hint}"`);
      report.expect(stillOpen, `the invalid name "${name}" was accepted`);
      report.expect(!/[a-z_]+\.[a-z_]+/.test(hint ?? ''), `the message for "${name}" shows a raw key`);
    }
    await session.type('#player-name', 'Steve_99');
    await session.click(labelsOf('common.save'));
    const outcome = await waitForWindowOrFailure(session, { id: instance.id, version: QUICK_VERSION, dataDir, timeout: 10 * MINUTE });
    report.expect(outcome.kind === 'window', `the valid name did not play: ${outcome.reason ?? ''}`);
    await waitForMenu(dataDir, instance.id);
    report.expect(newestGameLog(dataDir, instance.id).text.includes('Steve_99'), 'the game log does not show the name Steve_99');
    report.expect((await session.text()).includes('Steve_99'), 'the account chip does not show Steve_99');
    report.note('the valid name "Steve_99" reached the game and the account chip');
    await closeAndCheck(session, { instance, dataDir, report });
  });
}

async function closeLauncherWithGameOpen(context, report) {
  await withApp(context, report, async (session, dataDir) => {
    const instance = await createInstance(session, { version: QUICK_VERSION, name: 'cerrar ventana' });
    const window = await playUntilMenu(session, { instance, version: QUICK_VERSION, dataDir, report });
    const launcherPid = session.pid;
    await session.closeWindow();
    await sleep(6_000);
    report.expect(await isRunning(window.pid), 'the game stopped when the launcher window was closed');
    report.expect(await isRunning(launcherPid), 'the launcher process left while the game was open');
    report.note('window closed: the game kept running and the launcher process stayed without a window');
    const closedAt = Date.now();
    await pressCloseButton(window.pid);
    const launcherLeft = await waitFor(async () => !(await isRunning(launcherPid)), { timeout: 60_000, what: 'the launcher to leave' }).then(() => true, () => false);
    report.expect(launcherLeft, 'the launcher did not leave after the game ended');
    report.note(`game closed: the launcher left ${((Date.now() - closedAt) / 1000).toFixed(1)} s later`);
  });
}

async function twoGamesOfTheSameVersion(context, report, version) {
  await withApp(context, report, async (session, dataDir) => {
    const first = await createInstance(session, { version, name: 'uno' });
    const window = await playUntilMenu(session, { instance: first, version, dataDir, report });
    const second = await createInstance(session, { version, name: 'dos' });
    await pressPlay(session);
    const verdict = await waitFor(async () => {
      const events = await session.events();
      const failure = events.finished.find((event) => event.instance_id === second.id && event.outcome === 'failed');
      if (failure) return { failed: failure.error };
      const games = (await listGameProcesses(dataDir)).filter((game) => isGameWindowOf(game.title, version));
      return games.length >= 2 ? { opened: true } : null;
    }, { timeout: 10 * MINUTE, interval: 2_000, what: 'the second game or its error' });
    const firstAlive = (await listGameProcesses(dataDir)).some((game) => game.pid === window.pid);
    report.expect(firstAlive, 'the first game died when the second started');
    const shown = (await session.text()).replace(/\n+/g, ' | ');
    report.note(`${version}: second game ${verdict.opened ? 'opened too' : `failed with ${JSON.stringify(verdict.failed)}`}`);
    if (verdict.failed) {
      report.note(`on screen: ${shown.match(/(?:Descargando|Preparando|No se|El |Hubo)[^|]*\|?/)?.[0] ?? '(see below)'}`);
      report.expect(/[.!]\s/.test(await session.textOf('[role=alert]') ?? 'x. y'), 'the error of the second game has no readable message');
    }
    for (const name of ['dos', 'uno']) {
      await session.selectInstance(name);
      if (await session.hasButton(labelsOf('play.close_game'))) await session.click(labelsOf('play.close_game'));
      else if (await session.hasButton(labelsOf('play.dismiss'))) await session.click(labelsOf('play.dismiss'));
      await sleep(2_000);
    }
  });
}

export const CASES = {
  'path': pathWithSpacesAndAccents,
  'cancel': cancelAndResume,
  'repair': repairDamagedFiles,
  'memory': memoryLimits,
  'names': playerNames,
  'close-window': closeLauncherWithGameOpen,
  'two-legacy': (context, report) => twoGamesOfTheSameVersion(context, report, QUICK_VERSION),
  'two-modern': (context, report) => twoGamesOfTheSameVersion(context, report, '1.20.1'),
};

/** Runs one case by name and returns its report. */
export async function runCase(name, context) {
  console.log(`\n== ${name}`);
  const report = new CaseReport(name);
  await CASES[name](context, report);
  console.log(report.problems.length === 0 ? '   OK' : `   FAILED (${report.problems.length})`);
  return report;
}
