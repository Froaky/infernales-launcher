// Command line of scripts/matrix-versions.mjs.
import path from 'node:path';

/** The versions players really use, ending with whatever the newest stable one is. */
export const DEFAULT_VERSIONS = ['1.8.9', '1.12.2', '1.16.5', '1.18.2', '1.19.4', '1.20.1', '1.20.6', '1.21.1', 'latest'];

/** The name that stands for the newest stable version in `--versions`. */
export const LATEST = 'latest';

export const USAGE = `Plays Minecraft versions with the INSTALLED Infernales app and reports what happened.

Usage: node scripts/matrix-versions.mjs [options]

  --exe <file>              infernales-app.exe to test (default: the per-user install)
  --versions <list>         Comma separated, "latest" for the newest stable
                            (default: ${DEFAULT_VERSIONS.join(',')})
  --port <number>           Remote debugging port of the WebView (default: a free one)
  --work-dir <folder>       Where the temporary data folder is made (default: the system temp)
  --stable-seconds <n>      How long the game must stay up after reaching the menu (default: 10)
  --install-minutes <n>     Longest wait for one installation (default: 30)
  --keep-instances          Do not delete each instance after its run
  --multiplayer             Also check "Multiplayer" with the offline account: the button of the title
                            screen must be enabled and joining localhost (nothing listens there) must
                            be tried and refused. Writes options.txt in each temporary instance.
  --reuse-downloads <folder>  Copy the shared/ folder of an earlier data folder into the new one, so nothing is
                            downloaded again (for repeating a check: the install times then mean nothing)
  --screenshots <folder>    Save a PrintWindow picture of each game window there
  --json <file>             Also write the results as JSON
  --help                    This text

It opens real windows and downloads gigabytes: it is never part of CI. See docs/PRUEBAS-MANUALES.md.`;

const DEFAULTS = {
  exe: path.join(process.env.LOCALAPPDATA ?? '', 'Infernales', 'infernales-app.exe'),
  versions: DEFAULT_VERSIONS,
  port: null,
  workDir: null,
  stableSeconds: 10,
  installMinutes: 30,
  keepInstances: false,
  multiplayer: false,
  screenshots: null,
  reuseDownloads: null,
  json: null,
  help: false,
};

const TEXT_OPTIONS = { '--exe': 'exe', '--work-dir': 'workDir', '--screenshots': 'screenshots', '--reuse-downloads': 'reuseDownloads', '--json': 'json' };
const NUMBER_OPTIONS = { '--port': 'port', '--stable-seconds': 'stableSeconds', '--install-minutes': 'installMinutes' };

/**
 * Reads the command line. Throws an `Error` with a message for the person when it is wrong.
 * @param {string[]} argv
 */
export function parseArguments(argv) {
  const options = { ...DEFAULTS };
  for (let index = 0; index < argv.length; index += 1) {
    const flag = argv[index];
    if (flag === '--help') options.help = true;
    else if (flag === '--keep-instances') options.keepInstances = true;
    else if (flag === '--multiplayer') options.multiplayer = true;
    else if (flag === '--versions') options.versions = parseVersions(takeValue(argv, ++index, flag));
    else if (flag in TEXT_OPTIONS) options[TEXT_OPTIONS[flag]] = takeValue(argv, ++index, flag);
    else if (flag in NUMBER_OPTIONS) options[NUMBER_OPTIONS[flag]] = parsePositiveInteger(takeValue(argv, ++index, flag), flag);
    else throw new Error(`Unknown option: ${flag}`);
  }
  return options;
}

function takeValue(argv, index, flag) {
  const value = argv[index];
  if (value === undefined || value.startsWith('--')) throw new Error(`${flag} needs a value.`);
  return value;
}

function parsePositiveInteger(text, flag) {
  if (!/^\d+$/.test(text) || Number(text) === 0) throw new Error(`${flag} needs a whole number above zero, not "${text}".`);
  return Number(text);
}

function parseVersions(text) {
  const versions = text.split(',').map((version) => version.trim()).filter(Boolean);
  if (versions.length === 0) throw new Error('--versions needs at least one version.');
  const invalid = versions.find((version) => version !== LATEST && !/^[0-9][0-9A-Za-z._-]*$/.test(version));
  if (invalid) throw new Error(`"${invalid}" is not a version.`);
  return versions;
}
