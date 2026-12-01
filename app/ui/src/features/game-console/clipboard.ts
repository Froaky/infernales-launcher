/** What the browser gives to copy text: the asynchronous clipboard, and the old command. */
export interface ClipboardEnvironment {
  /** `navigator.clipboard.writeText`, when the page may use it. */
  writeText: ((text: string) => Promise<void>) | null;
  /** Copies with a hidden text box and `execCommand('copy')`; `true` when it worked. */
  copyWithSelection: (text: string) => boolean;
}

/**
 * Copies `text` to the clipboard. It must be called straight from the click that asked for
 * it: the asynchronous clipboard needs that user gesture, and so does the fallback.
 *
 * The first way is `navigator.clipboard.writeText`; if the page may not use it (it can be
 * refused inside some web views) the old selection command is tried before giving up.
 * @returns Whether the text reached the clipboard.
 */
export async function copyText(text: string, environment: ClipboardEnvironment = browserEnvironment()): Promise<boolean> {
  if (environment.writeText) {
    try {
      await environment.writeText(text);
      return true;
    } catch {
      // Refused: the selection command below does not need the permission.
    }
  }
  return environment.copyWithSelection(text);
}

/** The real browser: its clipboard and a hidden `<textarea>` for the fallback. */
export function browserEnvironment(): ClipboardEnvironment {
  const clipboard = typeof navigator === 'undefined' ? undefined : navigator.clipboard;
  return {
    writeText: clipboard ? (text) => clipboard.writeText(text) : null,
    copyWithSelection: copyWithHiddenTextBox,
  };
}

function copyWithHiddenTextBox(text: string): boolean {
  const box = document.createElement('textarea');
  box.value = text;
  box.setAttribute('readonly', '');
  box.style.position = 'fixed';
  box.style.opacity = '0';
  document.body.append(box);
  box.select();
  try {
    return document.execCommand('copy');
  } catch {
    return false;
  } finally {
    box.remove();
  }
}
