// Measures the first use of the INSTALLED (or freshly built) Infernales app: from an empty data
// folder to the game process running, counting the clicks a person makes. Typing a name is not
// a click. The plan asks for fewer than 3 (docs/PRUEBAS-MANUALES.md). Not part of `just check`:
// it opens a real window and downloads the game.
import { existsSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';

import { AppSession, findFreePort, labelsOf } from './matrix/app-driver.mjs';
import { waitFor } from './matrix/cdp-client.mjs';
import { openNewInstanceScreen } from './matrix/run-version.mjs';
import { killGames } from './matrix/windows-probe.mjs';

const MINUTE = 60_000;
const PLAYER_NAME = 'Primer_Uso';
const CLICK_LIMIT = 3;

function readOption(name) {
  const index = process.argv.indexOf(name);
  return index < 0 ? undefined : process.argv[index + 1];
}

async function main() {
  const exe = readOption('--exe');
  if (!exe || !existsSync(exe)) throw new Error('Pass --exe <path to infernales-app.exe>.');
  const dataDir = mkdtempSync(path.join(tmpdir(), 'infernales-primer-uso-'));
  let session = null;
  try {
    session = await AppSession.start({ exe, dataDir, port: Number(readOption('--port')) || (await findFreePort()) });
    const steps = [];
    // Step 1: "Create instance" on the empty library.
    await openNewInstanceScreen(session);
    steps.push(`click "${labelsOf('library.empty_action')[0]}" (the version, "My world" and the memory come chosen)`);
    // Typing is not a click.
    await session.type('#player-name', PLAYER_NAME);
    // Step 2: "Create and play".
    await session.click(labelsOf('new_instance.create_and_play'));
    steps.push(`type the player name, click "${labelsOf('new_instance.create_and_play')[0]}"`);
    await waitFor(async () => (await session.events()).games.some((event) => event.state === 'running'), {
      timeout: 15 * MINUTE, interval: 1_000, what: 'the game to be running',
    });
    console.log(`Clicks from an empty data folder to the game running: ${session.clicks}`);
    steps.forEach((step, index) => console.log(`${index + 1}. ${step}`));
    return session.clicks < CLICK_LIMIT ? 0 : 1;
  } finally {
    await killGames(dataDir);
    await session?.stop();
    rmSync(dataDir, { recursive: true, force: true });
  }
}

main().then(
  (code) => process.exit(code),
  (error) => {
    console.error(error.message);
    process.exit(2);
  },
);
