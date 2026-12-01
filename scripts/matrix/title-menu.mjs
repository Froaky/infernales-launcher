// Where the buttons of the title screen are and how to tell, from a picture, whether the
// "Multiplayer" one is usable. The layout is the same in every version of the matrix (a column of
// 200 x 20 buttons that starts at a quarter of the height plus 48, 24 apart) and the game picks
// the biggest GUI scale that leaves at least 320 x 240 units.

const MIN_GUI_WIDTH = 320;
const MIN_GUI_HEIGHT = 240;
const BUTTON_WIDTH = 200;
const BUTTON_HEIGHT = 20;
const BUTTON_PITCH = 24;
const FIRST_BUTTON_OFFSET = 48;
/** The sampled strip stays clear of the label, which is centered and narrower than this. */
const LABEL_FREE_FROM = 36;
const LABEL_FREE_TO = 94;
const SAMPLE_MARGIN = 4;
/** A disabled button is drawn much darker than an enabled one, whatever the background is. */
const DISABLED_RATIO = 0.75;

/** The GUI scale the game picks on its own for a window of this size. */
export function guiScale(width, height) {
  return Math.max(1, Math.min(Math.floor(width / MIN_GUI_WIDTH), Math.floor(height / MIN_GUI_HEIGHT)));
}

/** Centre of the button `index` (0 is "Singleplayer", 1 "Multiplayer"), in pixels of the game area. */
export function titleButtonCenter(width, height, index) {
  const scale = guiScale(width, height);
  const top = Math.floor(height / scale / 4) + FIRST_BUTTON_OFFSET + index * BUTTON_PITCH;
  return { x: Math.floor(width / 2), y: (top + BUTTON_HEIGHT / 2) * scale };
}

/** Two strips of the button `index`, at both sides of its label, in pixels of the game area. */
export function titleButtonStrips(width, height, index) {
  const scale = guiScale(width, height);
  const { x, y } = titleButtonCenter(width, height, index);
  const half = (BUTTON_HEIGHT / 2 - SAMPLE_MARGIN) * scale;
  const strip = (from, to) => ({ left: x + from * scale, top: y - half, width: (to - from) * scale, height: half * 2 });
  return [strip(-LABEL_FREE_TO, -LABEL_FREE_FROM), strip(LABEL_FREE_FROM, LABEL_FREE_TO)];
}

/** The brightness of an enabled button over any background: a blank (white or black) picture is outside. */
const READABLE_RANGE = [60, 200];

/** Whether the brightness measured on "Singleplayer" is that of a real button and not of a blank picture. */
export function isReadable(enabledBrightness) {
  return enabledBrightness > READABLE_RANGE[0] && enabledBrightness < READABLE_RANGE[1];
}

/** Whether the second button looks disabled next to the first, which is always enabled. */
export function looksDisabled(enabledBrightness, otherBrightness) {
  return otherBrightness < enabledBrightness * DISABLED_RATIO;
}

export { BUTTON_WIDTH };
