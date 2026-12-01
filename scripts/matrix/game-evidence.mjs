// Reads the output of a game to decide whether it reached the main menu or died on the way.

/**
 * Lines that only appear once the game has loaded its resources and sounds, which is what happens
 * right before the title screen: the sound engine (1.8 and later), OpenAL, or the texture atlas.
 */
const MENU_EVIDENCE = [
  /Sound engine started/,
  /OpenAL initialized/,
  /Created: \d+x\d+(?:x\d+)? .*atlas/,
];

/** Lines that mean the game cannot run. A stack trace of a mod or a skin lookup is not one of them. */
const FATAL_ERRORS = [
  /Could not create the Java Virtual Machine/,
  /A fatal error has been detected by the Java Runtime Environment/,
  /Exception in thread "main"/,
  /java\.lang\.UnsatisfiedLinkError/,
  /---- Minecraft Crash Report ----/,
  /Reported exception thrown!/,
  /Unable to launch/,
  /Error: Could not find or load main class/,
];

/** The first line of `logText` that proves the game loaded its resources, or `null`. */
export function findMenuEvidence(logText) {
  return findLine(logText, MENU_EVIDENCE);
}

/** The first line of `logText` that shows a fatal error, or `null`. */
export function findFatalError(logText) {
  return findLine(logText, FATAL_ERRORS);
}

/** Whether `title` is the title of the window of Minecraft `version` (`Minecraft 1.8.9`, `Minecraft* 1.16.5`). */
export function isGameWindowOf(title, version) {
  const escaped = version.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  return new RegExp(String.raw`^Minecraft\*?\s+${escaped}(?:\s|$)`).test(title);
}

function findLine(text, patterns) {
  for (const line of text.split(/\r?\n/)) {
    if (patterns.some((pattern) => pattern.test(line))) return line.trim();
  }
  return null;
}
