import assert from 'node:assert/strict';
import { test } from 'node:test';

import { formatBytes, formatSeconds, toMarkdownTable, toMultiplayerTable } from './report.mjs';

test('formats sizes in megabytes and gigabytes', () => {
  assert.equal(formatBytes(512 * 1024 ** 2), '512 MB');
  assert.equal(formatBytes(1.5 * 1024 ** 3), '1,50 GB');
  assert.equal(formatBytes(null), '-');
});

test('formats durations in seconds and minutes', () => {
  assert.equal(formatSeconds(45.4), '45 s');
  assert.equal(formatSeconds(125), '2 min 05 s');
  assert.equal(formatSeconds(undefined), '-');
});

test('writes one row per version and marks failures', () => {
  const table = toMarkdownTable([
    { version: '1.8.9', java: 'jre-legacy (8)', installSeconds: 70, windowSeconds: 80, downloadedBytes: 300 * 1024 ** 2, addedBytes: 450 * 1024 ** 2, exitCode: 1, problems: [] },
    { version: '1.7.10', problems: ['no window'] },
  ]);
  const lines = table.split('\n');
  assert.equal(lines.length, 4);
  assert.match(lines[2], /^\| 1\.8\.9 \| jre-legacy \(8\) \| 1 min 10 s \| 1 min 20 s \| 300 MB \| 450 MB \| 1 \| OK \|$/);
  assert.match(lines[3], /FALLA: no window/);
});

test('writes the multiplayer table with the button and the connection of each version', () => {
  const table = toMultiplayerTable([
    { version: '1.8.9', problems: [], multiplayer: { enabled: true, connection: 'refused', problems: [] } },
    { version: '1.16.5', problems: [], multiplayer: { enabled: false, connection: 'not-tried', problems: ['"Multiplayer" is disabled on the title screen'] } },
    { version: '1.7.10', problems: ['no window'] },
  ]);
  const lines = table.split('\n');
  assert.equal(lines[2], '| 1.8.9 | habilitado | intentó y fue rechazada | OK |');
  assert.match(lines[3], /^\| 1\.16\.5 \| EN GRIS \| - \| FALLA: "Multiplayer" is disabled/);
  assert.match(lines[4], /^\| 1\.7\.10 \| - \| - \| FALLA: no window \|$/);
});
