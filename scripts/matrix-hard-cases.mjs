// The hard cases of docs/PRUEBAS-MANUALES.md with the INSTALLED Infernales app: a path with
// accents, cancelling, repairing, memory, player names, closing the launcher, two games of one
// version. Like matrix-versions.mjs it opens windows and downloads gigabytes: never part of CI.
import { existsSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';

import { CASES, runCase } from './matrix/hard-cases.mjs';

const USAGE = `Usage: node scripts/matrix-hard-cases.mjs [--exe <file>] [--work-dir <folder>] [--cases <list>]

  --cases   Comma separated, any of: ${Object.keys(CASES).join(', ')} (default: all)`;

function read(argv) {
  const options = {
    exe: path.join(process.env.LOCALAPPDATA ?? '', 'Infernales', 'infernales-app.exe'),
    workDir: tmpdir(),
    cases: Object.keys(CASES),
  };
  for (let index = 0; index < argv.length; index += 2) {
    const [flag, value] = [argv[index], argv[index + 1]];
    if (flag === '--help') return null;
    if (value === undefined || value.startsWith('--')) throw new Error(`${flag} needs a value.\n\n${USAGE}`);
    if (flag === '--exe') options.exe = value;
    else if (flag === '--work-dir') options.workDir = value;
    else if (flag === '--cases') options.cases = value.split(',').map((name) => name.trim());
    else throw new Error(`Unknown option: ${flag}\n\n${USAGE}`);
  }
  const unknown = options.cases.find((name) => !(name in CASES));
  if (unknown) throw new Error(`Unknown case: ${unknown}\n\n${USAGE}`);
  return options;
}

async function main() {
  const options = read(process.argv.slice(2));
  if (!options) {
    console.log(USAGE);
    return 0;
  }
  if (!existsSync(options.exe)) throw new Error(`The app is not at ${options.exe}. Install it first, or pass --exe.`);
  const workDir = mkdtempSync(path.join(options.workDir, 'infernales-casos-'));
  const reports = [];
  try {
    for (const name of options.cases) reports.push(await runCase(name, { exe: options.exe, workDir }));
  } finally {
    rmSync(workDir, { recursive: true, force: true });
  }
  console.log('\nSummary');
  for (const report of reports) console.log(`  ${report.problems.length === 0 ? 'OK    ' : 'FAILED'} ${report.name}`);
  return reports.every((report) => report.problems.length === 0) ? 0 : 1;
}

main().then(
  (code) => process.exit(code),
  (error) => {
    console.error(error.message);
    process.exit(2);
  },
);
