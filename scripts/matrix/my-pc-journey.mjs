// The "Mi PC" journey with the real Infernales app (see scripts/matrix-my-pc.mjs and
// docs/PRUEBAS-MANUALES.md): the real hardware of this computer, a correction that persists across
// restarts, the recommendation of an instance that never ran and of one with an `options.txt`, applying
// only the ticked rows, the exact undo, the hand-off of the mods to the tray (nothing is installed) and
// ONE game of Minecraft 1.20.1 with the applied options.
import { createHash } from 'node:crypto';
import { execFile } from 'node:child_process';
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { promisify } from 'node:util';

import { labelsOf } from './app-driver.mjs';
import { sleep, waitFor } from './cdp-client.mjs';
import { newestGameLog } from './disk-usage.mjs';
import { closeGameFromTheApp, checkBackToNormal, pressPlay, waitForMenu, waitForWindowOrFailure } from './run-version.mjs';
import { captureWindow, listGameProcesses } from './windows-probe.mjs';

const run = promisify(execFile);
const VERSION = '1.20.1';
const MINUTE = 60_000;
/** The keys of `options.txt` that each row of the table writes (domain/tuning/options.rs). */
const OPTION_KEY = { render_distance: 'renderDistance', max_fps: 'maxFps', particles: 'particles', graphics_mode: 'graphicsMode' };
/** An `options.txt` the game would have written: one line per setting, some of them tuned by the rows. */
const HAND_MADE_OPTIONS = 'version:3465\nlang:es_ar\nfov:0.5\nguiScale:3\nrenderDistance:20\nmaxFps:260\nparticles:0\ngraphicsMode:2\n';

/** What a game that already ran left: the language and the interface size are the player's own. */
const PLAYER_OPTIONS = 'version:3465\nlang:es_ar\nguiScale:3\n';

const sha = (file) => (existsSync(file) ? createHash('sha256').update(readFileSync(file)).digest('hex') : null);
const exists = (session, selector) => session.evaluate(`Boolean(document.querySelector(${JSON.stringify(selector)}))`);
const textOf = async (session, selector) => ((await session.textOf(selector)) ?? '').replace(/\s+/g, ' ').trim();
const click = (session, selector) => session.evaluate(`(() => { const el = document.querySelector(${JSON.stringify(selector)}); el?.click(); return Boolean(el); })()`);

/** The lines of an `options.txt` as `key -> value`, or `null` when the file does not exist. */
function readOptions(file) {
  if (!existsSync(file)) return null;
  return Object.fromEntries(readFileSync(file, 'utf8').split(/\r?\n/).filter(Boolean).map((line) => [line.slice(0, line.indexOf(':')), line.slice(line.indexOf(':') + 1)]));
}

const files = (dataDir, id) => ({
  options: path.join(dataDir, 'instances', id, 'game', 'options.txt'),
  json: path.join(dataDir, 'instances', id, 'instance.json'),
  mods: path.join(dataDir, 'instances', id, 'game', 'mods'),
});

async function openMyPc(session) {
  await session.evaluate(`[...document.querySelectorAll('header nav button')].find((el) => ${JSON.stringify(labelsOf('nav.my_pc'))}.includes(el.innerText.split('\\n')[0].trim()))?.click()`);
  await waitFor(() => exists(session, '[data-field]'), { timeout: 20_000, what: 'the computer on the Mi PC screen' });
}

/** Scrolls the Mi PC screen to `selector` and saves a picture of the window (only the window, never the desktop). */
async function shot(session, shots, name, selector) {
  if (!shots) return;
  await session.evaluate(`document.querySelector(${JSON.stringify(selector)})?.scrollIntoView({ block: 'start' })`);
  await sleep(400);
  await captureWindow(session.pid, path.join(shots, `${name}.png`)).catch(() => undefined);
}

async function chooseInstance(session, id) {
  await session.evaluate(`(() => { const select = document.querySelector('#my-pc-instance'); select.value = ${JSON.stringify(id)}; select.dispatchEvent(new Event('change', { bubbles: true })); })()`);
  await waitFor(() => exists(session, `[data-setting="memory"]`), { timeout: 20_000, what: 'the table of recommendations' });
  await sleep(500);
}

/** The rows as the screen shows them: ticked, enabled and the texts of each cell. */
const tableRows = (session) => session.evaluate(`[...document.querySelectorAll('tr[data-setting]')].map((row) => ({
  setting: row.dataset.setting, ticked: row.querySelector('input').checked, disabled: row.querySelector('input').disabled,
  cells: [...row.querySelectorAll('th, td')].slice(1).map((cell) => cell.innerText.replace(/\\s+/g, ' ').trim()),
}))`);

async function setHardwareText(session, field, value) {
  await click(session, `[data-field="${field}"] dd .line button`);
  await waitFor(() => exists(session, `#my-pc-field-${field}`), { timeout: 5_000, what: `the box of ${field}` });
  await session.type(`#my-pc-field-${field}`, value);
  await click(session, `[data-field="${field}"] form button[type=submit]`);
}

/** The command line flags of the JVM of the game that matter here: heap size and tuned flags. */
async function javaFlags(pid) {
  const script = `(Get-CimInstance Win32_Process -Filter "ProcessId=${Number(pid)}").CommandLine`;
  const { stdout } = await run('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', script], { maxBuffer: 8 * 1024 * 1024 });
  return stdout.split(/\s+/).filter((part) => /^-X(mx|ms)|^-XX:/.test(part));
}

/**
 * Runs the journey. `start()` opens the app on the temporary data folder and returns an `AppSession`
 * (it is called again after a restart); `report` collects `note` and `expect`; `shots` is a folder or null.
 */
export async function runMyPcJourney({ start, dataDir, report, shots }) {
  let session = await start();
  try {
    await hardwareAndCorrection(session, { dataDir, report, shots });
    // The instances are made through the core (the wizard has no "create only" button), then the app restarts:
    // it also proves the correction of the hardware survives a restart.
    const instances = await createInstances(session);
    await session.stop();
    session = await start();
    await persistedCorrection(session, { dataDir, report });
    await recommendationOfAnInstanceThatNeverRan(session, instances.plain, { dataDir, report, shots });
    await instanceWithOptions(session, instances.fabric, { dataDir, report, shots });
    await playWithTheAppliedOptions(session, instances.plain, { dataDir, report, shots });
  } finally {
    await session.stop().catch(() => undefined);
  }
}

async function hardwareAndCorrection(session, { dataDir, report, shots }) {
  await openMyPc(session);
  const hardware = await session.invoke('detect_hardware');
  report.note(`detected by the core: ${JSON.stringify(hardware.detected)}`);
  report.note(`shown on the screen: ${(await textOf(session, 'section[aria-labelledby="my-pc-hardware"] dl'))}`);
  const rows = await session.evaluate(`[...document.querySelectorAll('[data-field]')].map((row) => [row.dataset.field, row.dataset.source])`);
  report.expect(rows.length === 6, 'the screen does not list the six parts of the computer');
  report.expect(rows.every(([field, source]) => (hardware.detected[{ cpu: 'cpu_name', threads: 'cpu_threads', memory: 'memory_mb', gpu: 'gpu_names', disk: 'disk', screen: 'screen' }[field]] === null) === (source === 'missing') || field === 'gpu'), 'a part is marked as detected although the core did not read it (or the other way round)');
  report.expect((await session.evaluate(`document.querySelectorAll('[data-source="detected"]').length`)) > 0, 'no part is marked as "Detectado"');
  await shot(session, shots, 'mi-pc-1-hardware', '#my-pc-title');

  const real = hardware.effective.cpu_threads;
  const corrected = real === 2 ? 3 : 2;
  // A wrong value shows the message of the screen, and then the one of the core, before a good one is saved.
  await setHardwareText(session, 'threads', 'ocho');
  await waitFor(() => exists(session, '#my-pc-hint-threads.hint--bad'), { timeout: 5_000, what: 'the error of a text that is not a number' });
  report.note(`typing "ocho": ${await textOf(session, '#my-pc-hint-threads')}`);
  await session.type('#my-pc-field-threads', '0');
  await click(session, '[data-field="threads"] form button[type=submit]');
  await waitFor(async () => /1024/.test(await textOf(session, '#my-pc-hint-threads')), { timeout: 5_000, what: 'the error of the core for 0 cores' });
  report.note(`typing "0": ${await textOf(session, '#my-pc-hint-threads')}`);
  await session.type('#my-pc-field-threads', String(corrected));
  await click(session, '[data-field="threads"] form button[type=submit]');
  await waitFor(() => exists(session, '[data-field="threads"][data-source="corrected"]'), { timeout: 10_000, what: 'the corrected mark' });
  report.note(`corrected cores ${real} -> ${corrected}: ${await textOf(session, '[data-field="threads"]')}`);
  await shot(session, shots, 'mi-pc-2-corrected', '[data-field="threads"]');
  const stored = JSON.parse(readFileSync(path.join(dataDir, 'hardware.json'), 'utf8'));
  report.note(`hardware.json: ${JSON.stringify(stored)}`);
  report.expect(JSON.stringify(stored).includes(String(corrected)), 'hardware.json does not hold the correction');
}

async function createInstances(session) {
  const make = async (name, loader) => (await session.invoke('create_instance', { request: { name, version: VERSION, loader, memory_mb: null } }));
  return { plain: await make('Mi PC 1.20.1', 'vanilla'), fabric: await make('Mi PC Fabric', 'fabric') };
}

async function persistedCorrection(session, { dataDir, report }) {
  await openMyPc(session);
  const source = await session.evaluate(`document.querySelector('[data-field="threads"]').dataset.source`);
  report.expect(source === 'corrected', `after restarting the app the cores are "${source}", not "corrected"`);
  report.note(`after restarting the app: ${await textOf(session, '[data-field="threads"]')}`);
  // Back to what was detected, in one click; the file keeps no correction.
  await click(session, '[data-field="threads"] dd .line button:nth-of-type(2)');
  await waitFor(() => exists(session, '[data-field="threads"][data-source="detected"]'), { timeout: 10_000, what: 'the detected mark again' });
  const stored = existsSync(path.join(dataDir, 'hardware.json')) ? JSON.parse(readFileSync(path.join(dataDir, 'hardware.json'), 'utf8')) : null;
  report.note(`hardware.json after "Usar lo detectado": ${JSON.stringify(stored)}`);
  const back = await session.invoke('detect_hardware');
  report.expect(back.corrections.cpu_threads === null, 'the correction is still stored after "Usar lo detectado"');
}

async function recommendationOfAnInstanceThatNeverRan(session, instance, { dataDir, report, shots }) {
  const where = files(dataDir, instance.id);
  report.expect(!existsSync(where.options), 'the new instance already has an options.txt');
  await session.evaluate(`[...document.querySelectorAll('header nav button')][0].click()`);
  await openMyPc(session);
  await chooseInstance(session, instance.id);
  const recommended = await session.invoke('recommend_tuning', { instance_id: instance.id });
  report.note(`PC class ${recommended.tier}; factors: ${recommended.factors.map((factor) => `${factor.subject}<=${factor.allows_up_to}`).join(', ')}`);
  const screenTier = await session.evaluate(`document.querySelector('.tier')?.dataset.tier`);
  report.expect(screenTier === recommended.tier, `the screen shows class ${screenTier}, the core says ${recommended.tier}`);
  report.expect((await session.evaluate(`document.querySelectorAll('li[data-subject]').length`)) === recommended.factors.length, 'the class does not show one line per factor');
  const rows = await tableRows(session);
  for (const row of rows) report.note(`row ${row.setting}: ${row.ticked ? '[x]' : '[ ]'}${row.disabled ? ' (disabled)' : ''} ${row.cells.join(' | ')}`);
  const mine = recommended.recommendations;
  report.expect(rows.every((row) => row.ticked === (mine.find((entry) => entry.setting === row.setting).is_change && row.setting !== 'performance_mods')), 'the ticked rows are not "rows that change, except the mods"');
  report.expect(rows.every((row) => row.disabled === !mine.find((entry) => entry.setting === row.setting).is_change), 'a row that changes nothing can be ticked');
  report.expect(mine.filter((entry) => OPTION_KEY[entry.setting]).every((entry) => entry.current === null), 'an option of an instance that never ran has a current value');
  await shot(session, shots, 'mi-pc-3-tier-and-table', '#my-pc-tier');
  report.expect(!(await session.evaluate(`document.querySelector('[data-action="undo"]').disabled === false`)), '"Deshacer" is enabled without a copy');

  // Apply everything except the particles: only the ticked rows may be written.
  const before = { json: sha(where.json), jsonText: readFileSync(where.json, 'utf8') };
  const untick = mine.find((entry) => entry.setting === 'particles' && entry.is_change) ? 'particles' : null;
  if (untick) await click(session, `tr[data-setting="${untick}"] input`);
  await click(session, '[data-action="apply"]');
  await waitFor(() => exists(session, '[data-outcome="applied"]'), { timeout: 20_000, what: 'the result of applying' });
  report.note(`result on screen: ${await textOf(session, '[data-outcome="applied"]')}`);
  await shot(session, shots, 'mi-pc-4-applied', '[data-outcome]');
  const written = readOptions(where.options);
  const expectedKeys = mine.filter((entry) => OPTION_KEY[entry.setting] && entry.is_change && entry.setting !== untick).map((entry) => OPTION_KEY[entry.setting]).sort();
  report.note(`options.txt created: ${JSON.stringify(written)}; instance.json before: ${before.jsonText.replace(/\s+/g, ' ')}; after: ${readFileSync(where.json, 'utf8').replace(/\s+/g, ' ')}`);
  report.expect(written !== null && JSON.stringify(Object.keys(written).sort()) === JSON.stringify(expectedKeys), `options.txt has ${JSON.stringify(Object.keys(written ?? {}))}, expected exactly ${JSON.stringify(expectedKeys)}`);
  report.expect(!untick || written?.particles === undefined, 'the unticked particles row was written');
  const after = JSON.parse(readFileSync(where.json, 'utf8'));
  const old = JSON.parse(before.jsonText);
  const memory = mine.find((entry) => entry.setting === 'memory');
  report.expect(memory.is_change ? after.memory_mb?.max === memory.recommended.value : after.memory_mb?.max === old.memory_mb?.max, 'memory_mb in instance.json does not follow the memory row');
  const untouched = Object.keys(old).filter((key) => !['memory_mb', 'jvm_arguments'].includes(key));
  report.expect(untouched.every((key) => JSON.stringify(after[key]) === JSON.stringify(old[key])), 'instance.json changed a field no row touches');
  const backups = path.join(dataDir, 'instances', instance.id, 'tuning-backups');
  report.note(`copies on disk: ${existsSync(backups) ? readdirSync(backups).join(', ') : 'none'}`);

  // Undo with the confirmation: the exact bytes come back and an instance that never ran has no options.txt again.
  report.expect(await session.evaluate(`document.querySelector('[data-action="undo"]').disabled === false`), '"Deshacer" is not enabled after applying');
  await click(session, '[data-action="undo"]');
  await waitFor(() => exists(session, 'dialog[open] [data-action="confirm-undo"]'), { timeout: 5_000, what: 'the confirmation of undoing' });
  report.note(`confirmation: ${await textOf(session, 'dialog[open]')}`);
  await shot(session, shots, 'mi-pc-5-undo-dialog', 'dialog[open]');
  report.expect(sha(where.json) !== before.json, 'the dialog restored something before the confirmation');
  await click(session, 'dialog[open] [data-action="confirm-undo"]');
  await waitFor(() => exists(session, '[data-outcome="undone"]'), { timeout: 20_000, what: 'the result of undoing' });
  report.expect(sha(where.json) === before.json, 'instance.json is not byte for byte what it was before applying');
  report.expect(!existsSync(where.options), 'options.txt still exists after undoing an instance that never had one');
  report.expect(await session.evaluate(`document.querySelector('[data-action="undo"]').disabled === true`), '"Deshacer" stays enabled with no copy left');
}

async function instanceWithOptions(session, instance, { dataDir, report, shots }) {
  const where = files(dataDir, instance.id);
  mkdirSync(path.dirname(where.options), { recursive: true });
  writeFileSync(where.options, HAND_MADE_OPTIONS);
  const startJson = sha(where.json);
  const startOptions = sha(where.options);
  await chooseInstance(session, instance.id);
  await click(session, 'tr[data-setting="performance_mods"] input');
  await click(session, '[data-action="apply"]');
  await waitFor(() => exists(session, '[data-outcome="applied"]'), { timeout: 20_000, what: 'the result of applying with an options.txt' });
  const written = readOptions(where.options);
  report.note(`options.txt with the player's own lines, after applying: ${JSON.stringify(written)}`);
  const hand = readOptions(where.options) ?? {};
  report.expect(hand.lang === 'es_ar' && hand.fov === '0.5' && hand.guiScale === '3' && hand.version === '3465', 'a line the rows do not touch changed in options.txt');
  report.expect(Object.keys(hand).length === Object.keys(readOptionsFromText(HAND_MADE_OPTIONS)).length, 'options.txt gained or lost lines');
  report.note(`after applying the performance mods row: ${await textOf(session, '[data-outcome="applied"]')}`);

  // The mods are only offered: the tray shows the plan and nothing is installed without pressing "Instalar".
  await waitFor(() => exists(session, '[data-action="continue-mods"]'), { timeout: 5_000, what: 'the button to continue with the mods' });
  await click(session, '[data-action="continue-mods"]');
  await waitFor(() => exists(session, '.tray[data-phase="ready"]'), { timeout: 90_000, what: 'the plan of the performance mods in the tray' });
  report.note(`the tray: ${(await textOf(session, '.tray')).slice(0, 300)}`);
  const installButton = await session.evaluate(`Boolean(document.querySelector('.tray [data-action="install"]:not(:disabled)'))`);
  report.expect(installButton, 'the tray offers no "Instalar" button for the performance mods');
  await shot(session, shots, 'mi-pc-6-mods-tray', '.tray');
  await sleep(1_500);
  const jars = existsSync(where.mods) ? readdirSync(where.mods).filter((name) => name.endsWith('.jar')) : [];
  report.expect(jars.length === 0, `mods were installed without confirming: ${jars.join(', ')}`);
  report.expect(await exists(session, '.tray[data-phase="ready"]'), 'the tray left the plan on its own');
  await session.evaluate(`[...document.querySelectorAll('.tray button')].find((el) => ${JSON.stringify(labelsOf('mods.tray.clear'))}.includes(el.innerText.trim()))?.click()`);

  // Back in Mi PC, undoing restores both files exactly.
  await openMyPc(session);
  await chooseInstance(session, instance.id);
  await click(session, '[data-action="undo"]');
  await waitFor(() => exists(session, 'dialog[open] [data-action="confirm-undo"]'), { timeout: 5_000, what: 'the confirmation of undoing' });
  await click(session, 'dialog[open] [data-action="confirm-undo"]');
  await waitFor(() => exists(session, '[data-outcome="undone"]'), { timeout: 20_000, what: 'the result of undoing' });
  report.expect(sha(where.options) === startOptions, 'options.txt is not byte for byte what the player had');
  report.expect(sha(where.json) === startJson, 'instance.json is not byte for byte what it was');
}

function readOptionsFromText(text) {
  return Object.fromEntries(text.split(/\r?\n/).filter(Boolean).map((line) => [line.slice(0, line.indexOf(':')), line.slice(line.indexOf(':') + 1)]));
}

/** Applies the recommendation to the plain instance and plays it ONCE: the game must honour what was written. */
async function playWithTheAppliedOptions(session, instance, { dataDir, report, shots }) {
  const where = files(dataDir, instance.id);
  // As if the game had already run once: the player's language and interface size must survive the tuning and be read by the game.
  mkdirSync(path.dirname(where.options), { recursive: true });
  writeFileSync(where.options, PLAYER_OPTIONS);
  await openMyPc(session);
  await chooseInstance(session, instance.id);
  const recommended = await session.invoke('recommend_tuning', { instance_id: instance.id });
  await click(session, '[data-action="apply"]');
  await waitFor(() => exists(session, '[data-outcome="applied"]'), { timeout: 20_000, what: 'the result of applying before playing' });
  const written = readOptions(where.options);
  const wanted = Object.fromEntries(recommended.recommendations.filter((entry) => OPTION_KEY[entry.setting]).map((entry) => [OPTION_KEY[entry.setting], entry.recommended]));
  report.note(`written before playing: ${JSON.stringify(written)}; the rows recommended: ${JSON.stringify(wanted)}`);
  const settings = JSON.parse(readFileSync(where.json, 'utf8'));
  report.note(`instance.json before playing: memory_mb ${settings.memory_mb?.max}, jvm_arguments ${JSON.stringify(settings.jvm_arguments)}`);

  await session.evaluate(`[...document.querySelectorAll('header nav button')][0].click()`);
  await sleep(500);
  await session.selectInstance(instance.name);
  const since = Date.now();
  await pressPlay(session);
  const outcome = await waitForWindowOrFailure(session, { id: instance.id, version: VERSION, dataDir, timeout: 25 * MINUTE, since });
  report.expect(outcome.kind === 'window', `the game did not open: ${outcome.reason ?? ''}`);
  if (outcome.kind !== 'window') return;
  report.note(`game window: "${outcome.window.title}"`);
  const flags = await javaFlags(outcome.window.pid);
  report.note(`flags of the JVM: ${flags.join(' ')}`);
  report.expect(flags.includes(`-Xmx${settings.memory_mb?.max}M`), `the JVM does not run with -Xmx${settings.memory_mb?.max}M`);
  const menu = await waitForMenu(dataDir, instance.id);
  report.expect(!menu.fatal, `fatal error in the game log: ${menu.fatal}`);
  await sleep(10_000);
  // The game reads options.txt at start; if it writes the file back, its own values show what it understood.
  const seen = readOptions(where.options);
  report.note(`options.txt after the game reached its menu: ${JSON.stringify(seen)}`);
  const honoured = Object.entries(written ?? {}).filter(([key]) => seen?.[key] !== undefined);
  report.expect(seen !== null && honoured.every(([key, value]) => seen[key] === value), `the game changed a value the app wrote: ${JSON.stringify(honoured)}`);
  report.note(`the game ${Object.keys(seen ?? {}).length > Object.keys(written ?? {}).length ? 'rewrote options.txt with all its keys (it parsed the file and kept the values)' : 'did not rewrite options.txt while running'}`);
  report.note(`end of the game log: ${newestGameLog(dataDir, instance.id).text.split(/\r?\n/).slice(-6).join(' | ')}`);
  if (shots) await captureWindow(outcome.window.pid, path.join(shots, 'mi-pc-7-game.png')).catch(() => undefined);
  await closeGameFromTheApp(session, { id: instance.id, dataDir, problems: report.problems });
  await checkBackToNormal(session, report.problems);
  const afterClose = readOptions(where.options);
  report.note(`options.txt after closing the game: ${JSON.stringify(afterClose)}`);
  const gone = (await listGameProcesses(dataDir)).length === 0;
  report.expect(gone, 'a java process of the run is still alive');
}
