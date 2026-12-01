// Looks at and pokes the window of a running game through PowerShell, the way a person would:
// a picture of that one window (`PrintWindow`, never the desktop) and mouse and key messages posted
// to it (the real cursor and the keyboard of the person are never used).
import { execFile } from 'node:child_process';
import { promisify } from 'node:util';

const run = promisify(execFile);
const POWERSHELL = ['-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-Command'];
const WM_MOUSEMOVE = 0x0200;
const WM_LBUTTONDOWN = 0x0201;
const WM_LBUTTONUP = 0x0202;
const WM_KEYDOWN = 0x0100;
const WM_KEYUP = 0x0101;
const WM_CHAR = 0x0102;
const MK_LBUTTON = 0x0001;
export const KEYS = { enter: { virtual: 0x0d, scan: 0x1c }, escape: { virtual: 0x1b, scan: 0x01 }, tab: { virtual: 0x09, scan: 0x0f } };

const NATIVE = `
Add-Type -TypeDefinition @"
using System; using System.Drawing; using System.Drawing.Imaging; using System.Runtime.InteropServices;
public static class GameWindow {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] static extern bool ClientToScreen(IntPtr h, ref POINT p);
  [DllImport("user32.dll")] static extern bool PrintWindow(IntPtr h, IntPtr dc, uint flags);
  [DllImport("user32.dll")] static extern bool IsIconic(IntPtr h);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] static extern bool ShowWindow(IntPtr h, int command);
  [DllImport("user32.dll")] static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int w, int h2, uint flags);
  [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr h);
  public static string State(IntPtr h) { return (IsWindowVisible(h) ? "visible" : "hidden") + "," + (IsIconic(h) ? "minimized" : "normal"); }
  public static void Raise(IntPtr h) {
    if (IsIconic(h)) ShowWindow(h, 9);
    SetWindowPos(h, new IntPtr(-1), 0, 0, 0, 0, 0x0001 | 0x0002 | 0x0040);
    SetWindowPos(h, new IntPtr(-2), 0, 0, 0, 0, 0x0001 | 0x0002 | 0x0040);
    SetForegroundWindow(h);
  }
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint message, IntPtr wParam, IntPtr lParam);
  public static string Measure(IntPtr handle, string regions) {
    RECT w, c; GetWindowRect(handle, out w); GetClientRect(handle, out c);
    POINT origin = new POINT(); ClientToScreen(handle, ref origin);
    int offsetX = origin.X - w.L, offsetY = origin.Y - w.T;
    using (var bmp = new Bitmap(Math.Max(1, w.R - w.L), Math.Max(1, w.B - w.T)))
    using (var g = Graphics.FromImage(bmp)) {
      IntPtr dc = g.GetHdc(); PrintWindow(handle, dc, 2); g.ReleaseHdc(dc);
      var parts = new System.Collections.Generic.List<string>();
      foreach (var region in regions.Split(';')) {
        if (region.Length == 0) continue;
        var n = region.Split(',');
        int x = int.Parse(n[0]) + offsetX, y = int.Parse(n[1]) + offsetY, rw = int.Parse(n[2]), rh = int.Parse(n[3]);
        double sum = 0; int count = 0;
        for (int j = y; j < y + rh; j += 2) for (int i = x; i < x + rw; i += 2) {
          if (i < 0 || j < 0 || i >= bmp.Width || j >= bmp.Height) continue;
          Color p = bmp.GetPixel(i, j); sum += 0.299 * p.R + 0.587 * p.G + 0.114 * p.B; count++;
        }
        parts.Add((count == 0 ? 0 : sum / count).ToString(System.Globalization.CultureInfo.InvariantCulture));
      }
      return (c.R - c.L) + "x" + (c.B - c.T) + "|" + string.Join(";", parts);
    }
  }
}
"@ -ReferencedAssemblies System.Drawing`;

async function powershell(script) {
  const { stdout } = await run('powershell.exe', [...POWERSHELL, script], { maxBuffer: 8 * 1024 * 1024 });
  return stdout.trim();
}

/**
 * The size of the game area of process `pid` and the mean brightness (0 to 255) of each region, given
 * in pixels of that area as `{ left, top, width, height }`.
 * @returns {Promise<{ width: number, height: number, brightness: number[] }>}
 */
export async function measureGameWindow(pid, regions) {
  const text = regions.map((r) => [r.left, r.top, r.width, r.height].map(Math.round).join(',')).join(';');
  const output = await powershell(`${NATIVE}
    $p = Get-Process -Id ${Number(pid)} -ErrorAction Stop
    [GameWindow]::Measure($p.MainWindowHandle, '${text}')`);
  const [size, values] = output.split('|');
  const [width, height] = size.split('x').map(Number);
  return { width, height, brightness: values.split(';').filter(Boolean).map(Number) };
}

/** Posts a list of `[message, wParam, lParam]` to the window of `pid`, in order. */
async function post(pid, messages) {
  const lines = messages.map(([message, wParam, lParam]) => `[void][GameWindow]::PostMessage($h, ${message}, [IntPtr]${wParam}, [IntPtr]${lParam})`);
  await powershell(`${NATIVE}
    $p = Get-Process -Id ${Number(pid)} -ErrorAction Stop
    $h = $p.MainWindowHandle
    ${lines.join('\n    ')}`);
}

const point = (x, y) => (Math.round(y) << 16) | Math.round(x);

/** Moves to a point of the game area and presses and releases the left button there. */
export async function clickGameWindow(pid, x, y) {
  const at = point(x, y);
  await post(pid, [[WM_MOUSEMOVE, 0, at], [WM_LBUTTONDOWN, MK_LBUTTON, at], [WM_LBUTTONUP, 0, at]]);
}

/** Types `text` into the game, one character message at a time. */
export async function typeIntoGameWindow(pid, text) {
  await post(pid, [...text].map((character) => [WM_CHAR, character.codePointAt(0), 0]));
}

/** Presses and releases a key of `KEYS`. */
export async function pressGameKey(pid, key) {
  const down = 1 | (key.scan << 16);
  const up = down | (1 << 30) | (1 << 31);
  await post(pid, [[WM_KEYDOWN, key.virtual, down], [WM_KEYUP, key.virtual, up]]);
}

/** Brings the game window to the front (a window behind others is drawn blank by `PrintWindow`). */
export async function raiseGameWindow(pid) {
  return powershell(`${NATIVE}
    $p = Get-Process -Id ${Number(pid)} -ErrorAction Stop
    $before = [GameWindow]::State($p.MainWindowHandle)
    [GameWindow]::Raise($p.MainWindowHandle)
    "$before"`);
}
