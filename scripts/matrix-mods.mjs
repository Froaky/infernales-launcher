// The whole mods journey with the real Infernales app and the real Modrinth (see
// scripts/matrix/mods-journey.mjs and docs/PRUEBAS-MANUALES.md). Opens windows and downloads the
// game: never part of `just check` or CI.
import { existsSync, mkdirSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';

import { AppSession, findFreePort } from './matrix/app-driver.mjs';
import { runModsJourney } from './matrix/mods-journey.mjs';
import { killGames } from './matrix/windows-probe.mjs';

const USAGE = 'Usage: node scripts/matrix-mods.mjs --exe <infernales-app.exe> [--screenshots <folder>]';

function readOption(name) {
  const index = process.argv.indexOf(name);
  return index < 0 ? undefined : process.argv[index + 1];
}

/** What the journey found: notes and the problems that make it fail. */
class Report {
  notes = [];
  problems = [];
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

async function main() {
  const exe = readOption('--exe');
  if (!exe || !existsSync(exe)) throw new Error(USAGE);
  const shots = readOption('--screenshots') ?? null;
  if (shots) mkdirSync(shots, { recursive: true });
  // A new folder for everything the run does: the player's own data folder is never used.
  const dataDir = mkdtempSync(path.join(tmpdir(), 'infernales-mods-'));
  console.log(`Data folder of this run: ${dataDir}`);
  const report = new Report();
  let session = null;
  try {
    session = await AppSession.start({ exe, dataDir, port: await findFreePort() });
    await runModsJourney(session, { dataDir, report, shots });
  } catch (error) {
    report.expect(false, `the journey stopped: ${error.message}`);
  } finally {
    await killGames(dataDir);
    await session?.stop();
    rmSync(dataDir, { recursive: true, force: true });
  }
  console.log(report.problems.length === 0 ? '\nOK' : `\nFAILED:\n${report.problems.map((problem) => `  - ${problem}`).join('\n')}`);
  return report.problems.length === 0 ? 0 : 1;
}

main().then(
  (code) => process.exit(code),
  (error) => {
    console.error(error.message);
    process.exit(2);
  },
);
