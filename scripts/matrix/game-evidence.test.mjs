import assert from 'node:assert/strict';
import { test } from 'node:test';

import { findFatalError, findMenuEvidence, isGameWindowOf } from './game-evidence.mjs';

test('finds the sound engine of a modern game as proof of the menu', () => {
  const log = '[12:00:01] [Render thread/INFO]: Setting user: Steve\n[12:00:09] [Render thread/INFO]: Sound engine started\n';
  assert.match(findMenuEvidence(log), /Sound engine started/);
});

test('finds OpenAL in the output of a 1.8 game', () => {
  assert.match(findMenuEvidence('[INFO] [Client thread] SoundSystem: OpenAL initialized.\n'), /OpenAL initialized/);
});

test('finds the texture atlas when the sound line is missing', () => {
  assert.match(findMenuEvidence('[INFO] Created: 1024x512x4 minecraft:textures/atlas/blocks.png-atlas'), /atlas/);
});

test('finds no proof in a log that stops while loading', () => {
  assert.equal(findMenuEvidence('[INFO] Setting user: Steve\n[INFO] Backend library: LWJGL version 3.3.1\n'), null);
});

test('reports a crash report and a missing JVM as fatal', () => {
  assert.match(findFatalError('---- Minecraft Crash Report ----\n// Oops'), /Crash Report/);
  assert.match(findFatalError('Error: Could not create the Java Virtual Machine.'), /Java Virtual Machine/);
});

test('does not report a skin lookup failure as fatal', () => {
  const log = '[WARN] Failed to fetch profile\njava.net.UnknownHostException: sessionserver.mojang.com\n\tat java.base/x';
  assert.equal(findFatalError(log), null);
});

test('matches the window title of the right version only', () => {
  assert.equal(isGameWindowOf('Minecraft 1.8.9', '1.8.9'), true);
  assert.equal(isGameWindowOf('Minecraft* 1.16.5', '1.16.5'), true);
  assert.equal(isGameWindowOf('Minecraft 1.20.1 - Singleplayer', '1.20.1'), true);
  assert.equal(isGameWindowOf('Minecraft 1.20.10', '1.20.1'), false);
  assert.equal(isGameWindowOf('Minecraft 1x20x1', '1.20.1'), false);
  assert.equal(isGameWindowOf('Infernales', '1.20.1'), false);
});
