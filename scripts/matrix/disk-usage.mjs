// Measures the data folder of a run, by the places the architecture documents (ARQUITECTURA.md 12).
import { existsSync, lstatSync, readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';

/** The size in bytes of every file under `folder` (links are not followed). 0 when it does not exist. */
export function folderSize(folder) {
  if (!existsSync(folder)) return 0;
  let total = 0;
  for (const entry of readdirSync(folder, { withFileTypes: true })) {
    const child = path.join(folder, entry.name);
    total += entry.isDirectory() ? folderSize(child) : lstatSync(child).size;
  }
  return total;
}

/** Sizes of what is shared by all instances, of the instances, and of everything. */
export function measureDataFolder(dataDir) {
  const shared = (name) => folderSize(path.join(dataDir, 'shared', name));
  const parts = {
    libraries: shared('libraries'),
    assets: shared('assets'),
    versions: shared('versions'),
    runtimes: shared('runtimes'),
    instances: folderSize(path.join(dataDir, 'instances')),
  };
  return { ...parts, total: Object.values(parts).reduce((sum, bytes) => sum + bytes, 0) };
}

/** What `after` has that `before` did not, part by part. */
export function growth(before, after) {
  return Object.fromEntries(Object.keys(after).map((part) => [part, after[part] - before[part]]));
}

/**
 * The Java of a game: the runtime component of its executable and the version its `release`
 * file declares, such as `java-runtime-gamma (21.0.7)`.
 */
export function describeJava(executablePath) {
  const match = /[\\/]runtimes[\\/]([^\\/]+)[\\/]bin[\\/]java\.exe$/i.exec(executablePath);
  if (!match) return 'unknown';
  const component = match[1];
  const releaseFile = path.join(executablePath, '..', '..', 'release');
  const declared = existsSync(releaseFile) ? /JAVA_VERSION="([^"]+)"/.exec(readFileSync(releaseFile, 'utf8')) : null;
  return declared ? `${component} (${declared[1]})` : component;
}

/** The text of the newest `infernales-*.log` of an instance, or an empty text. */
export function newestGameLog(dataDir, instanceId) {
  const folder = path.join(dataDir, 'instances', instanceId, 'logs');
  if (!existsSync(folder)) return { file: null, text: '' };
  const files = readdirSync(folder).filter((name) => /^infernales-.*\.log$/.test(name)).sort();
  const file = files.at(-1) ?? null;
  return { file, text: file ? readFileSync(path.join(folder, file), 'utf8') : '' };
}
