// The multiplayer part of the matrix: with the offline account, is "Multiplayer" usable on the
// title screen, and does the game really try to connect when it is asked to join a server?
//
// It never talks to a server that is not ours: the address typed is `localhost`, where nothing
// listens, so the expected end is a refused connection. The game window is looked at and poked
// through its own window messages (see `game-window.mjs`); nothing touches the real cursor.
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';

import { sleep } from './cdp-client.mjs';
import { clickGameWindow, KEYS, measureGameWindow, pressGameKey, typeIntoGameWindow } from './game-window.mjs';
import { guiScale, looksDisabled, titleButtonCenter, titleButtonStrips } from './title-menu.mjs';
import { newestGameLog } from './disk-usage.mjs';

/** The options the temporary instance starts with: no welcome screen (1.19.4 and later) and no multiplayer notice. */
export const TEST_OPTIONS = 'onboardAccessibility:false\nskipMultiplayerWarning:true\n';
const SETTLE_MILLISECONDS = 1_500;
const CONNECTION_WAIT = 12_000;
/** What the game writes when it cannot reach a server, in every version of the matrix. */
const CONNECTION_FAILURE = /Couldn't connect to server/;
/** The address that is typed: this computer, port 25565 (the default), where nothing listens. */
export const LOCAL_ADDRESS = 'localhost';

/** Writes `options.txt` in the game folder of an instance that has not run yet. */
export function prepareGameOptions(dataDir, instanceId) {
  const folder = path.join(dataDir, 'instances', instanceId, 'game');
  mkdirSync(folder, { recursive: true });
  writeFileSync(path.join(folder, 'options.txt'), TEST_OPTIONS);
}

/**
 * Whether "Multiplayer" of the title screen is enabled, by comparing its colour with
 * "Singleplayer" (a disabled button is drawn darker).
 * @returns {Promise<{ enabled: boolean, singleplayer: number, multiplayer: number, width: number, height: number }>}
 */
export async function readMultiplayerButton(pid) {
  const { width, height } = await measureGameWindow(pid, []);
  const regions = [0, 1].flatMap((index) => titleButtonStrips(width, height, index));
  const { brightness } = await measureGameWindow(pid, regions);
  const average = (a, b) => (a + b) / 2;
  const singleplayer = average(brightness[0], brightness[1]);
  const multiplayer = average(brightness[2], brightness[3]);
  return { enabled: !looksDisabled(singleplayer, multiplayer), singleplayer, multiplayer, width, height };
}

/**
 * Opens "Multiplayer" > "Direct Connection", types `localhost` and joins.
 * @returns {Promise<'refused' | 'no-attempt'>} whether the game tried to connect and failed, as it should.
 */
export async function joinLocalhost(pid, { dataDir, instanceId, width, height }) {
  const logLength = newestGameLog(dataDir, instanceId).text.length;
  const multiplayer = titleButtonCenter(width, height, 1);
  await clickGameWindow(pid, multiplayer.x, multiplayer.y);
  await sleep(SETTLE_MILLISECONDS);
  const direct = directConnectionButton(width, height);
  await clickGameWindow(pid, direct.x, direct.y);
  await sleep(SETTLE_MILLISECONDS);
  // The box is not always the focused one (the mouse rests over "Cancel" in some versions): click it.
  const field = addressField(width, height);
  await clickGameWindow(pid, field.x, field.y);
  await sleep(SETTLE_MILLISECONDS / 2);
  await typeIntoGameWindow(pid, LOCAL_ADDRESS);
  await pressGameKey(pid, KEYS.enter);
  const deadline = Date.now() + CONNECTION_WAIT;
  while (Date.now() < deadline) {
    await sleep(500);
    const added = newestGameLog(dataDir, instanceId).text.slice(logLength);
    if (CONNECTION_FAILURE.test(added)) return 'refused';
  }
  return 'no-attempt';
}

/** "Direct Connection" is the middle one of the three buttons 52 units above the bottom of the server list. */
function directConnectionButton(width, height) {
  const scale = guiScale(width, height);
  return { x: Math.floor(width / 2), y: (height / scale - 52 + 10) * scale };
}

/** The address box of "Direct Connection" is 200 x 20 units wide, 116 units from the top. */
function addressField(width, height) {
  const scale = guiScale(width, height);
  return { x: Math.floor(width / 2), y: (116 + 10) * scale };
}

/** Everything of the multiplayer part for one running game; never throws. */
export async function checkMultiplayer(pid, { version, dataDir, instanceId, screenshotsDir, capture }) {
  const result = { enabled: null, connection: 'not-tried', brightness: null, problems: [] };
  try {
    const button = await readMultiplayerButton(pid);
    result.enabled = button.enabled;
    result.brightness = { singleplayer: Math.round(button.singleplayer), multiplayer: Math.round(button.multiplayer) };
    if (!button.enabled) {
      result.problems.push('"Multiplayer" is disabled on the title screen');
      return result;
    }
    result.connection = await joinLocalhost(pid, { dataDir, instanceId, ...button });
    if (screenshotsDir) await capture(pid, path.join(screenshotsDir, `${version}-localhost.png`)).catch(() => undefined);
    if (result.connection !== 'refused') result.problems.push('the game did not try to connect to localhost');
  } catch (error) {
    result.problems.push(`multiplayer check: ${error.message}`);
  }
  return result;
}
