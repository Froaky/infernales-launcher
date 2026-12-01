// Looks at processes and windows through PowerShell. Everything it touches belongs to the
// folder it is given: a `java.exe` whose file lives under the temporary data folder.
import { execFile } from 'node:child_process';
import { promisify } from 'node:util';

const run = promisify(execFile);
const POWERSHELL = ['-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-Command'];

async function powershell(script) {
  const { stdout } = await run('powershell.exe', [...POWERSHELL, script], { maxBuffer: 8 * 1024 * 1024 });
  return stdout.trim();
}

/** Single quotes for a PowerShell string. */
function quote(text) {
  return `'${text.replaceAll("'", "''")}'`;
}

/**
 * The `java.exe` processes started from `dataDir` (the games of this run, never the player's own).
 * @returns {Promise<Array<{ pid: number, title: string, memoryMb: number, path: string }>>}
 */
export async function listGameProcesses(dataDir) {
  const script = `
    $root = ${quote(dataDir)}
    $games = @(Get-CimInstance Win32_Process -Filter "Name='java.exe'" |
      Where-Object { $_.ExecutablePath -and $_.ExecutablePath.StartsWith($root, [StringComparison]::OrdinalIgnoreCase) } |
      ForEach-Object {
        $p = Get-Process -Id $_.ProcessId -ErrorAction SilentlyContinue
        if ($p) { [pscustomobject]@{ pid = $p.Id; title = $p.MainWindowTitle; memoryMb = [int]($p.WorkingSet64 / 1MB); path = $_.ExecutablePath } }
      })
    ConvertTo-Json -InputObject $games -Compress`;
  const text = await powershell(script);
  return text ? JSON.parse(text) : [];
}

/** Title of the main window of process `pid`, or an empty text. */
export async function windowTitleOf(pid) {
  return powershell(`(Get-Process -Id ${Number(pid)} -ErrorAction SilentlyContinue).MainWindowTitle`);
}

/** Asks the main window of process `pid` to close, like the X button does. */
export async function closeMainWindow(pid) {
  await powershell(`$p = Get-Process -Id ${Number(pid)} -ErrorAction SilentlyContinue; if ($p) { [void]$p.CloseMainWindow() }`);
}

const SEND_CLOSE_TYPE = `
Add-Type -MemberDefinition '[DllImport("user32.dll")] public static extern bool PostMessage(IntPtr window, uint message, IntPtr wParam, IntPtr lParam);' -Name Close -Namespace Matrix`;

/**
 * Closes the window of process `pid` the way the X button does (a system command), which is what
 * a game expects. `closeMainWindow` sends a bare close message, and LWJGL 2 (Minecraft 1.8 to
 * 1.12) does not leave on that one: its window goes away and the game keeps drawing.
 */
export async function pressCloseButton(pid) {
  await powershell(`${SEND_CLOSE_TYPE}
    $p = Get-Process -Id ${Number(pid)} -ErrorAction Stop
    [void][Matrix.Close]::PostMessage($p.MainWindowHandle, 0x112, [IntPtr]0xF060, [IntPtr]0)`);
}

/** Whether process `pid` is running. */
export async function isRunning(pid) {
  return (await powershell(`if (Get-Process -Id ${Number(pid)} -ErrorAction SilentlyContinue) { 'yes' } else { 'no' }`)) === 'yes';
}

/** Ends process `pid` and its children. */
export async function killTree(pid) {
  await run('taskkill.exe', ['/PID', String(pid), '/T', '/F']).catch(() => undefined);
}

/** Ends every `java.exe` of `dataDir`. */
export async function killGames(dataDir) {
  for (const game of await listGameProcesses(dataDir)) await killTree(game.pid);
}

const CAPTURE_TYPE = `
Add-Type -TypeDefinition @"
using System; using System.Drawing; using System.Drawing.Imaging; using System.Runtime.InteropServices;
public static class WindowShot {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] static extern bool PrintWindow(IntPtr h, IntPtr dc, uint flags);
  public static void Save(IntPtr handle, string path) {
    RECT r; GetWindowRect(handle, out r);
    using (var bmp = new Bitmap(Math.Max(1, r.R - r.L), Math.Max(1, r.B - r.T)))
    using (var g = Graphics.FromImage(bmp)) {
      IntPtr dc = g.GetHdc(); PrintWindow(handle, dc, 2); g.ReleaseHdc(dc);
      bmp.Save(path, ImageFormat.Png);
    }
  }
}
"@ -ReferencedAssemblies System.Drawing`;

/**
 * Saves a picture of the main window of process `pid` with `PrintWindow`: only that window,
 * never the desktop.
 */
export async function captureWindow(pid, file) {
  await powershell(`${CAPTURE_TYPE}
    $p = Get-Process -Id ${Number(pid)} -ErrorAction Stop
    [WindowShot]::Save($p.MainWindowHandle, ${quote(file)})`);
}
