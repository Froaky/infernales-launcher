// Plays a list of Minecraft versions with the INSTALLED Infernales app, one at a time, and
// prints a table with what happened. Not part of `just check` or CI: it opens real windows and
// downloads gigabytes. See docs/PRUEBAS-MANUALES.md.
import { cpSync, existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';

import { LATEST, parseArguments, USAGE } from './matrix/arguments.mjs';
import { AppSession, findFreePort } from './matrix/app-driver.mjs';
import { toMarkdownTable, toMultiplayerTable } from './matrix/report.mjs';
import { runVersion } from './matrix/run-version.mjs';
import { killGames } from './matrix/windows-probe.mjs';

const MINUTE = 60_000;

async function newestStable(session) {
  const releases = await session.invoke('list_versions', { kinds: ['release'] });
  return releases[0].id;
}

async function main() {
  const options = parseArguments(process.argv.slice(2));
  if (options.help) {
    console.log(USAGE);
    return 0;
  }
  if (!existsSync(options.exe)) throw new Error(`The app is not at ${options.exe}. Install it first, or pass --exe.`);
  if (options.screenshots) mkdirSync(options.screenshots, { recursive: true });

  // A new folder for everything the run does: the player's own data folder is never used.
  const dataDir = mkdtempSync(path.join(options.workDir ?? tmpdir(), 'infernales-matriz-'));
  console.log(`Data folder of this run: ${dataDir}`);
  if (options.reuseDownloads) cpSync(path.join(options.reuseDownloads, 'shared'), path.join(dataDir, 'shared'), { recursive: true });
  const results = [];
  let session = null;
  try {
    session = await AppSession.start({ exe: options.exe, dataDir, port: options.port ?? (await findFreePort()) });
    for (const requested of options.versions) {
      const version = requested === LATEST ? await newestStable(session) : requested;
      console.log(`\n== ${version}${requested === LATEST ? ' (newest stable)' : ''}`);
      const result = await runVersion(session, version, {
        dataDir,
        installTimeout: options.installMinutes * MINUTE,
        stableSeconds: options.stableSeconds,
        screenshotsDir: options.screenshots,
        keepInstance: options.keepInstances,
        multiplayer: options.multiplayer,
      });
      results.push(result);
      console.log(result.problems.length === 0 ? '   OK' : `   FAILED: ${result.problems.join('; ')}`);
    }
  } finally {
    await killGames(dataDir);
    await session?.stop();
    rmSync(dataDir, { recursive: true, force: true });
  }
  console.log(`\n${toMarkdownTable(results)}`);
  if (options.multiplayer) console.log(`\n${toMultiplayerTable(results)}`);
  if (options.json) writeFileSync(options.json, JSON.stringify(results, null, 2));
  return results.every((result) => result.problems.length === 0) ? 0 : 1;
}

main().then(
  (code) => process.exit(code),
  (error) => {
    console.error(error.message);
    process.exit(2);
  },
);
