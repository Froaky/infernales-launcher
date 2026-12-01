// The multiplayer part of the matrix: with the offline account, is "Multiplayer" usable, and does
// the game really try to connect when it is asked to join a server?
//
// It never talks to a server that is not ours: the address is `localhost`, where nothing listens,
// so the expected end is a refused connection. The game window is looked at and poked through its
// own window messages (see `game-window.mjs`); nothing touches the real cursor or the keyboard.
//
// The proof that counts is the functional one: if the game tried to connect, "Multiplayer" was
// enabled (a disabled button ignores the click and no screen opens). The colour of the button is
// a second, visual reading, available only while the screen is shown (a locked session draws every
// window blank); it can only turn a pass into a failure when it clearly says "disabled".
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';

import { sleep } from './cdp-client.mjs';
import { newestGameLog } from './disk-usage.mjs';
import { clickGameWindow, measureGameWindow, raiseGameWindow } from './game-window.mjs';
import { guiScale, isReadable, looksDisabled, titleButtonCenter, titleButtonStrips } from './title-menu.mjs';

/** The address of this computer, where nothing listens on the default port. */
export const LOCAL_ADDRESS = 'localhost';
/**
 * What the temporary instance starts with: no welcome screen (1.19.4 and later), no multiplayer notice,
 * and `localhost` as the last server, so "Direct Connection" opens with the address already typed
 * (typing into the window is unreliable across the input libraries of the matrix).
 */
export const TEST_OPTIONS = `onboardAccessibility:false\nskipMultiplayerWarning:true\nlastServer:${LOCAL_ADDRESS}\n`;
const SETTLE_MILLISECONDS = 1_500;
const READ_ATTEMPTS = 3;
const CONNECTION_WAIT = 12_000;
/** What the game writes when it cannot reach a server, in every version of the matrix. */
const CONNECTION_FAILURE = /Couldn't connect to server/;

/** Writes `options.txt` in the game folder of an instance that has not run yet. */
export function prepareGameOptions(dataDir, instanceId) {
  const folder = path.join(dataDir, 'instances', instanceId, 'game');
  mkdirSync(folder, { recursive: true });
  writeFileSync(path.join(folder, 'options.txt'), TEST_OPTIONS);
}

/**
 * The visual reading of "Multiplayer": enabled or not, comparing its colour with "Singleplayer" (a
 * disabled button is drawn darker). The window is brought to the front first, and a blank picture
 * (a window behind others, a locked session) is looked at again and then reported as `null`: it
 * must never pass for an enabled button.
 * @returns {Promise<{ enabled: boolean | null, singleplayer: number, multiplayer: number, width: number, height: number }>}
 */
export async function readMultiplayerButton(pid) {
  let reading = null;
  for (let attempt = 0; attempt < READ_ATTEMPTS; attempt += 1) {
    await raiseGameWindow(pid);
    await sleep(SETTLE_MILLISECONDS);
    reading = await measureButtons(pid);
    if (isReadable(reading.singleplayer)) {
      return { ...reading, enabled: !looksDisabled(reading.singleplayer, reading.multiplayer) };
    }
  }
  return { ...reading, enabled: null };
}

async function measureButtons(pid) {
  const { width, height } = await measureGameWindow(pid, []);
  const regions = [0, 1].flatMap((index) => titleButtonStrips(width, height, index));
  const { brightness } = await measureGameWindow(pid, regions);
  const average = (a, b) => (a + b) / 2;
  return { singleplayer: average(brightness[0], brightness[1]), multiplayer: average(brightness[2], brightness[3]), width, height };
}

/**
 * Opens "Multiplayer" > "Direct Connection" (which shows `localhost`, from `options.txt`) and joins.
 * @returns {Promise<'refused' | 'no-attempt'>} whether the game tried to connect and failed, as it should.
 */
export async function joinLocalhost(pid, { dataDir, instanceId, width, height }) {
  const logLength = newestGameLog(dataDir, instanceId).text.length;
  const scale = guiScale(width, height);
  const center = Math.floor(width / 2);
  const multiplayer = titleButtonCenter(width, height, 1);
  // The three buttons of the server list sit 52 units above the bottom; "Join Server" of the
  // direct connection screen is 96 + 12 units below a quarter of the height.
  const steps = [
    [multiplayer.x, multiplayer.y],
    [center, (height / scale - 52 + 10) * scale],
    [center, (Math.floor(height / scale / 4) + 96 + 12 + 10) * scale],
  ];
  for (const [x, y] of steps) {
    await clickGameWindow(pid, x, y);
    await sleep(SETTLE_MILLISECONDS);
  }
  const deadline = Date.now() + CONNECTION_WAIT;
  while (Date.now() < deadline) {
    const added = newestGameLog(dataDir, instanceId).text.slice(logLength);
    if (CONNECTION_FAILURE.test(added)) return 'refused';
    await sleep(500);
  }
  return 'no-attempt';
}

/** Everything of the multiplayer part for one running game; never throws. */
export async function checkMultiplayer(pid, { version, dataDir, instanceId, screenshotsDir, capture }) {
  const result = { enabled: null, connection: 'not-tried', brightness: null, problems: [] };
  try {
    const button = await readMultiplayerButton(pid);
    result.brightness = { singleplayer: Math.round(button.singleplayer), multiplayer: Math.round(button.multiplayer) };
    if (button.enabled === false) {
      result.enabled = false;
      result.problems.push('"Multiplayer" is disabled on the title screen');
      return result;
    }
    result.connection = await joinLocalhost(pid, { dataDir, instanceId, ...button });
    if (screenshotsDir) await capture(pid, path.join(screenshotsDir, `${version}-localhost.png`)).catch(() => undefined);
    if (result.connection === 'refused') {
      // The game opened the server list, the direct connection and tried to connect: the button works.
      result.enabled = true;
    } else {
      result.problems.push('the game did not try to connect to localhost');
    }
  } catch (error) {
    result.problems.push(`multiplayer check: ${error.message}`);
  }
  return result;
}
