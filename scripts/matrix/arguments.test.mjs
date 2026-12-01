import assert from 'node:assert/strict';
import { test } from 'node:test';

import { DEFAULT_VERSIONS, parseArguments } from './arguments.mjs';

test('uses the default versions when none are given', () => {
  assert.deepEqual(parseArguments([]).versions, DEFAULT_VERSIONS);
});

test('reads a list of versions, the port and the flags', () => {
  const options = parseArguments(['--versions', '1.8.9, latest', '--port', '9333', '--keep-instances']);
  assert.deepEqual(options.versions, ['1.8.9', 'latest']);
  assert.equal(options.port, 9333);
  assert.equal(options.keepInstances, true);
});

test('rejects an option it does not know', () => {
  assert.throws(() => parseArguments(['--nope']), /Unknown option: --nope/);
});

test('rejects an option without a value', () => {
  assert.throws(() => parseArguments(['--port']), /--port needs a value/);
  assert.throws(() => parseArguments(['--exe', '--keep-instances']), /--exe needs a value/);
});

test('rejects a port that is not a positive whole number', () => {
  assert.throws(() => parseArguments(['--port', '0']), /whole number above zero/);
  assert.throws(() => parseArguments(['--port', 'abc']), /whole number above zero/);
});

test('rejects a version that cannot be a version', () => {
  assert.throws(() => parseArguments(['--versions', '1.8.9,../evil']), /"..\/evil" is not a version/);
  assert.throws(() => parseArguments(['--versions', ',']), /at least one version/);
});

test('checks multiplayer only when asked to', () => {
  assert.equal(parseArguments([]).multiplayer, false);
  assert.equal(parseArguments(['--multiplayer']).multiplayer, true);
});

test('reads the folder whose downloads are reused', () => {
  assert.equal(parseArguments([]).reuseDownloads, null);
  assert.equal(parseArguments(['--reuse-downloads', 'C:/data']).reuseDownloads, 'C:/data');
});
