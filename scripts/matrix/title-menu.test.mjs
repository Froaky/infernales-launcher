import assert from 'node:assert/strict';
import { test } from 'node:test';

import { guiScale, isReadable, looksDisabled, titleButtonCenter, titleButtonStrips } from './title-menu.mjs';

test('picks the GUI scale the game picks for its default window', () => {
  assert.equal(guiScale(854, 480), 2);
  assert.equal(guiScale(1920, 1080), 4);
  assert.equal(guiScale(300, 200), 1);
});

test('finds the Singleplayer and Multiplayer buttons of the default window', () => {
  assert.deepEqual(titleButtonCenter(854, 480, 0), { x: 427, y: 236 });
  assert.deepEqual(titleButtonCenter(854, 480, 1), { x: 427, y: 284 });
});

test('samples both sides of the label inside the button', () => {
  const [left, right] = titleButtonStrips(854, 480, 1);
  assert.ok(left.left >= 427 - 100 * 2 && left.left + left.width <= 427 - 30 * 2);
  assert.ok(right.left >= 427 + 30 * 2 && right.left + right.width <= 427 + 100 * 2);
  assert.ok(left.top >= 274 - 10 * 2 && left.top + left.height <= 294 + 10 * 2);
});

test('tells a dark button from an enabled one', () => {
  assert.equal(looksDisabled(120, 45), true);
  assert.equal(looksDisabled(120, 118), false);
  assert.equal(looksDisabled(60, 52), false);
});

test('does not take a blank picture for a button', () => {
  assert.equal(isReadable(255), false);
  assert.equal(isReadable(0), false);
  assert.equal(isReadable(110.8), true);
});
