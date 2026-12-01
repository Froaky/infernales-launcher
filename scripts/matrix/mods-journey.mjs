// The whole mods journey with the real app and the real Modrinth, driven like a person would: a
// Fabric 1.20.1 instance made with the wizard, Iris alone (it drags Sodium in), a recipe, a
// cancelled installation, an update, removals with and without dependents, a jar added by hand,
// and the game itself, whose log must show Fabric loading the installed mods.
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';

import { labelsOf } from './app-driver.mjs';
import { sleep, waitFor } from './cdp-client.mjs';
import { newestGameLog } from './disk-usage.mjs';
import { closeGameFromTheApp, createInstance, checkBackToNormal, pressPlay, waitForMenu, waitForWindowOrFailure } from './run-version.mjs';
import { captureWindow } from './windows-probe.mjs';

const MINUTE = 60_000;
const VERSION = '1.20.1';
const INSTANCE_NAME = 'Mods 1.20.1';
/** A project of Modrinth with Fabric files for newer versions only (checked 2026-12-01). */
const MOD_WITHOUT_1_20_1 = 'right-click-to-close-menu';

/** Presses the enabled button inside `scope` whose text matches `pattern` (a source string). */
async function press(session, scope, pattern) {
  const done = await session.evaluate(`(() => {
    const re = new RegExp(${JSON.stringify(pattern)});
    const root = document.querySelector(${JSON.stringify(scope)}) ?? document;
    const button = [...root.querySelectorAll('button')].find((el) => !el.disabled && re.test(el.innerText.replace(/\\s+/g, ' ').trim()));
    button?.click();
    return Boolean(button);
  })()`);
  if (!done) throw new Error(`No enabled button /${pattern}/ inside ${scope}.`);
}

const exists = (session, selector) => session.evaluate(`Boolean(document.querySelector(${JSON.stringify(selector)}))`);
const texts = (session, selector) => session.evaluate(`[...document.querySelectorAll(${JSON.stringify(selector)})].map((el) => el.innerText.replace(/\\s+/g, ' ').trim())`);
const waitPhase = (session, phase, timeout = 5 * MINUTE) => waitFor(() => exists(session, `.tray[data-phase="${phase}"]`), { timeout, interval: 300, what: `the tray in "${phase}"` });
const showView = async (session, view) => {
  await session.evaluate(`document.querySelector('[data-view="${view}"]').click()`);
  await sleep(400);
};

/** The `.jar` files of the mods folder of an instance, sorted. */
function jarsOf(dataDir, id) {
  const folder = path.join(dataDir, 'instances', id, 'game', 'mods');
  try {
    return readdirSync(folder).filter((name) => name.endsWith('.jar')).sort();
  } catch {
    return [];
  }
}

const stagingOf = (dataDir, id) => {
  try {
    return readdirSync(path.join(dataDir, 'instances', id, 'mods-staging'));
  } catch {
    return [];
  }
};

async function pickRecipe(session, recipeId) {
  await showView(session, 'recipes');
  await session.evaluate(`document.querySelector('[data-recipe="${recipeId}"]').click()`);
  await waitPhase(session, 'ready', 60_000);
  return texts(session, '.tray .entry');
}

async function installAndWait(session, report, what) {
  const startedAt = Date.now();
  await session.evaluate(`document.querySelector('.tray [data-action="install"]').click()`);
  await waitPhase(session, 'done');
  report.note(`${what}: installed in ${((Date.now() - startedAt) / 1000).toFixed(1)} s. Tray: ${(await session.textOf('.tray')).replace(/\s+/g, ' ').slice(0, 220)}`);
  await press(session, '.tray', '^(Cerrar|Close)$');
}

/** Runs the journey. `report` collects `note` and `expect`; `shots` is a folder for window captures or null. */
export async function runModsJourney(session, { dataDir, report, shots }) {
  // 1. A Fabric instance with the wizard: "With mods" and "Choose for me".
  const instance = await createModsInstance(session, report);

  // 2. Iris alone: Sodium arrives as its dependency, in the summary.
  await showView(session, 'search');
  await waitFor(() => exists(session, '.list .row'), { timeout: 60_000, what: 'the first page of mods' });
  await session.type('#mods-search-text', 'iris');
  await press(session, 'form[role=search]', '^(Buscar|Search)$');
  await waitFor(() => exists(session, '.row[data-mod="iris"]'), { timeout: 60_000, what: 'Iris in the results' });
  await session.evaluate(`document.querySelector('.row[data-mod="iris"] [data-action="add"]').click()`);
  await waitPhase(session, 'ready', 60_000);
  const summary = await texts(session, '.tray .entry');
  report.note(`summary of Iris alone: ${summary.join(' | ')}`);
  report.expect(summary.some((line) => /sodium/i.test(line) && /Iris/i.test(line)), 'Sodium is not shown as a dependency of Iris');
  report.expect(await exists(session, '.tray .entry--dep'), 'no entry is marked as a dependency');
  if (shots) await captureWindow(session.pid, path.join(shots, 'mods-plan-iris.png')).catch(() => undefined);
  await installAndWait(session, report, 'Iris and Sodium');
  report.expect(jarsOf(dataDir, instance.id).some((name) => /sodium/i.test(name)) && jarsOf(dataDir, instance.id).some((name) => /iris/i.test(name)), 'Iris and Sodium are not in the mods folder');

  // 3. Sodium cannot be removed while Iris is there.
  await showView(session, 'installed');
  await waitFor(() => exists(session, '.row[data-mod="sodium"]'), { timeout: 10_000, what: 'Sodium in the installed list' });
  await session.evaluate(`document.querySelector('.row[data-mod="sodium"] [data-action="remove"]').click()`);
  await waitFor(() => exists(session, 'dialog[open] [data-action="include-dependents"]'), { timeout: 10_000, what: 'the blocked removal' });
  report.expect(!(await exists(session, 'dialog[open] [data-action="confirm-removal"]')), 'removing Sodium alone is offered while Iris needs it');
  report.note(`removing Sodium: ${(await session.textOf('dialog[open]')).replace(/\s+/g, ' ')}`);
  await session.evaluate(`document.querySelector('dialog[open] [data-action="keep"]').click()`);
  await sleep(300);

  // 4. The performance recipe, through the tray.
  const performance = await pickRecipe(session, 'smooth-performance');
  report.note(`summary of the performance recipe: ${performance.join(' | ')}`);
  report.expect(performance.length >= 4, 'the performance recipe lists fewer than 4 mods');
  await installAndWait(session, report, 'performance recipe');

  // 5. A cancelled installation, and then the same one to the end.
  await pickRecipe(session, 'quality-of-life');
  const before = jarsOf(dataDir, instance.id);
  await session.evaluate(`document.querySelector('.tray [data-action="install"]').click()`);
  await waitPhase(session, 'installing', 30_000);
  await press(session, '.tray', `^(${labelsOf('common.cancel').join('|')})$`);
  await waitFor(async () => !(await exists(session, '.tray[data-phase="installing"]')), { timeout: MINUTE, interval: 200, what: 'the installation to stop' });
  const phase = await session.evaluate(`document.querySelector('.tray').dataset.phase`);
  const after = jarsOf(dataDir, instance.id);
  report.note(`cancelled mid-way: tray in "${phase}", jars before ${before.length}, after ${after.length}, leftovers in mods-staging: ${stagingOf(dataDir, instance.id).length}`);
  report.expect(phase === 'cancelled' || phase === 'done', `after cancelling the tray is in "${phase}"`);
  if (phase === 'cancelled') {
    report.expect(after.length === before.length, 'jars appeared in the mods folder after cancelling');
    report.expect(stagingOf(dataDir, instance.id).length === 0, 'files stayed in mods-staging after cancelling');
    await installAndWait(session, report, 'quality-of-life recipe, again');
  } else {
    report.note('the installation finished before the cancel arrived (small files and a fast connection)');
    await press(session, '.tray', '^(Cerrar|Close)$').catch(() => undefined);
  }

  // 6. A mod without a version for 1.20.1: a warning, and the rest goes on (the screens cannot reach one: search hides them).
  const plan = await session.invoke('plan_mod_install', { instance_id: instance.id, selection: { kind: 'projects', project_ids: [MOD_WITHOUT_1_20_1, 'lithium'] } });
  report.note(`plan with a mod that has no 1.20.1 version: skipped ${JSON.stringify(plan.skipped)}`);
  report.expect(plan.skipped.some((item) => item.reason.kind === 'no_compatible_version' || item.reason.kind === 'not_found'), 'a mod without a version for 1.20.1 was not reported as skipped');

  // 7. "Update all": make Sodium look old, then update.
  await makeOld(dataDir, instance.id, 'sodium');
  await showView(session, 'installed');
  await sleep(500);
  await press(session, '.main', `^(${labelsOf('mods.installed.update_all').join('|')})$`);
  await waitPhase(session, 'ready', 60_000);
  const updates = await texts(session, '.tray .entry');
  report.note(`update all: ${updates.join(' | ')}`);
  report.expect(updates.length === 1 && /sodium/i.test(updates[0]), 'update all does not list only Sodium');
  await installAndWait(session, report, 'update all');
  await showView(session, 'installed');
  await press(session, '.main', `^(${labelsOf('mods.installed.update_all').join('|')})$`);
  await waitFor(() => exists(session, '.tray[data-phase="up-to-date"]'), { timeout: 60_000, what: 'everything up to date' });
  report.note('update all afterwards: every mod is on its newest version');
  await press(session, '.tray', '^(Cerrar|Close)$');

  // 8. Removing a mod nobody needs, and one that others need together with them.
  await removeWithConfirmation(session, 'lithium', report, dataDir, instance.id);
  await session.evaluate(`document.querySelector('.row[data-mod="sodium"] [data-action="remove"]').click()`);
  await waitFor(() => exists(session, 'dialog[open] [data-action="include-dependents"]'), { timeout: 10_000, what: 'the blocked removal' });
  await session.evaluate(`document.querySelector('dialog[open] [data-action="include-dependents"]').click()`);
  await waitFor(() => exists(session, 'dialog[open] [data-action="confirm-removal"]'), { timeout: 10_000, what: 'the removal of Sodium with Iris' });
  report.note(`removing Sodium together with Iris: ${(await session.textOf('dialog[open]')).replace(/\s+/g, ' ')}`);
  await session.evaluate(`document.querySelector('dialog[open] [data-action="confirm-removal"]').click()`);
  await waitFor(async () => !(await exists(session, '.row[data-mod="sodium"]')) && !(await exists(session, '.row[data-mod="iris"]')), { timeout: 20_000, what: 'Sodium and Iris to leave the list' });
  report.expect(!jarsOf(dataDir, instance.id).some((name) => /sodium|iris/i.test(name)), 'Sodium or Iris stayed in the mods folder');

  // 9. Play it: the log must show Fabric and the installed mods.
  await playAndCheck(session, { instance, dataDir, report, shots });

  // 10. A jar the player put there by hand is shown and never touched (after playing: a made-up one would break Fabric).
  const folder = path.join(dataDir, 'instances', instance.id, 'game', 'mods');
  mkdirSync(folder, { recursive: true });
  writeFileSync(path.join(folder, 'hecho-a-mano.jar'), 'not a real mod');
  await showView(session, 'recipes');
  await showView(session, 'installed');
  await waitFor(() => exists(session, '[data-external="hecho-a-mano.jar"]'), { timeout: 10_000, what: 'the jar added by hand' }).then(
    () => report.note('the jar added by hand shows as "added by hand"'),
    () => report.expect(false, 'the jar added by hand is not listed'),
  );
}

async function createModsInstance(session, report) {
  const startedAt = Date.now();
  await session.click(labelsOf('library.empty_action'));
  await waitFor(() => exists(session, 'dialog[open] .current b'), { timeout: 30_000, what: 'the new instance screen' });
  await session.evaluate(`document.querySelector('dialog[open] input[value="mods"]').click()`);
  session.clicks += 1;
  await session.click(labelsOf('new_instance.change_version'));
  await waitFor(() => session.evaluate("document.querySelectorAll('[role=option]').length > 0"), { timeout: 30_000, what: 'the list of versions' });
  await session.chooseVersion(VERSION);
  await waitFor(() => session.evaluate("!document.querySelector('dialog[open] .note')?.innerText.includes('…') && Boolean(document.querySelector('dialog[open] .note'))"), { timeout: 30_000, what: 'the loader to be checked' });
  report.note(`"With mods" on ${VERSION}: ${(await session.textOf('dialog[open] .note')).replace(/\s+/g, ' ')}`);
  await session.type('#instance-name', INSTANCE_NAME);
  await session.type('#player-name', 'Mods_Prueba');
  await session.click(labelsOf('new_instance.create_and_mods'));
  await waitFor(() => exists(session, 'section.mods .views'), { timeout: 30_000, what: 'the Mods tab on "What do you want to achieve?"' });
  const entries = await session.invoke('list_instances');
  const created = entries.find((entry) => entry.status === 'ok' && entry.instance.name === INSTANCE_NAME)?.instance;
  report.expect(created?.loader === 'fabric' && Boolean(created.loader_version), 'the instance was not created with Fabric');
  report.note(`created ${INSTANCE_NAME}: loader ${created?.loader} ${created?.loader_version}, ${session.clicks} clicks, ${((Date.now() - startedAt) / 1000).toFixed(1)} s`);
  return { id: created.id, name: INSTANCE_NAME };
}

async function removeWithConfirmation(session, slug, report, dataDir, id) {
  await showView(session, 'installed');
  await session.evaluate(`document.querySelector('.row[data-mod="${slug}"] [data-action="remove"]').click()`);
  await waitFor(() => exists(session, 'dialog[open] [data-action="confirm-removal"]'), { timeout: 10_000, what: `the removal of ${slug}` });
  report.note(`removing ${slug} (nobody needs it): ${(await session.textOf('dialog[open]')).replace(/\s+/g, ' ')}`);
  await session.evaluate(`document.querySelector('dialog[open] [data-action="confirm-removal"]').click()`);
  await waitFor(async () => !(await exists(session, `.row[data-mod="${slug}"]`)), { timeout: 20_000, what: `${slug} to leave the list` });
  report.expect(!jarsOf(dataDir, id).some((name) => name.includes(slug)), `${slug} stayed in the mods folder`);
}

/** Writes an older version id into `mods.json`, so the next update has something to do. */
async function makeOld(dataDir, id, slug) {
  const file = path.join(dataDir, 'instances', id, 'mods.json');
  const registry = JSON.parse(readFileSync(file, 'utf8'));
  const mod = registry.mods.find((entry) => entry.slug === slug);
  if (!mod) throw new Error(`${slug} is not in mods.json`);
  mod.version = 'oldversion';
  mod.version_number = '0.0.1-old';
  writeFileSync(file, JSON.stringify(registry, null, 2));
}

async function playAndCheck(session, { instance, dataDir, report, shots }) {
  await session.evaluate(`[...document.querySelectorAll('header nav button')][0].click()`);
  await sleep(500);
  await session.selectInstance(instance.name);
  const since = Date.now();
  await pressPlay(session);
  const outcome = await waitForWindowOrFailure(session, { id: instance.id, version: VERSION, dataDir, timeout: 20 * MINUTE, since });
  report.expect(outcome.kind === 'window', `the game did not open: ${outcome.reason ?? ''}`);
  if (outcome.kind !== 'window') {
    report.note(`end of the game log: ${newestGameLog(dataDir, instance.id).text.split(/\r?\n/).slice(-25).join(' | ')}`);
    return;
  }
  report.note(`game window: "${outcome.window.title}"`);
  const menu = await waitForMenu(dataDir, instance.id);
  report.expect(!menu.fatal, `fatal error in the game log: ${menu.fatal}`);
  const { text } = newestGameLog(dataDir, instance.id);
  const loading = text.split(/\r?\n/).filter((line) => /Loading \d+ mods?|Loading Minecraft .* with Fabric Loader/i.test(line)).slice(0, 4);
  report.note(`Fabric in the game log: ${loading.join(' | ') || '(no line found)'}`);
  const installed = jarsOf(dataDir, instance.id).length;
  report.expect(loading.some((line) => /Fabric Loader/i.test(line)), 'the log does not show Fabric Loader');
  report.expect(loading.some((line) => /Loading \d+ mods?/i.test(line)), 'the log does not say how many mods Fabric loaded');
  const modNames = text.split(/\r?\n/).filter((line) => /^\s*-\s+\S+ \S+/.test(line)).slice(0, 30).map((line) => line.trim());
  report.note(`mods the game listed (${modNames.length}) with ${installed} jars in the folder: ${modNames.slice(0, 12).join(' ; ')}`);
  await sleep(8_000);
  if (shots) await captureWindow(outcome.window.pid, path.join(shots, 'game-with-mods.png')).catch(() => undefined);
  await closeGameFromTheApp(session, { id: instance.id, dataDir, problems: report.problems });
  await checkBackToNormal(session, report.problems);
}
