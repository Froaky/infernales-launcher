<#
.SYNOPSIS
  Smoke test of the Windows installer: install, open, check it stays alive, uninstall.

.DESCRIPTION
  1. Installs the given NSIS installer silently (/S, per user, no administrator).
  2. Opens the installed app with INFERNALES_DATA_DIR pointing to a new temporary folder, so
     the data of the person running this is never touched.
  3. Checks that the app is still running after -AliveSeconds, and that its window opened.
  4. Closes it, uninstalls silently and checks that the install folder and the Windows
     uninstall entry are gone.

  It refuses to run when Infernales is already installed, because it would uninstall it.
  The same script runs on a developer's machine and in release.yml. Exit code 0 means it passed.

.PARAMETER Installer
  Path of Infernales_<version>_x64-setup.exe.

.PARAMETER AliveSeconds
  How long the app has to stay running. Default: 10.

.PARAMETER TimeoutSeconds
  Longest wait for the app window and for the uninstaller to finish. Default: 60.

.EXAMPLE
  powershell -NoProfile -ExecutionPolicy Bypass -File scripts/smoke-installer.ps1 -Installer .\Infernales_0.1.0_x64-setup.exe
#>
param(
    [Parameter(Mandatory = $true)][string]$Installer,
    [int]$AliveSeconds = 10,
    [int]$TimeoutSeconds = 60
)

$ErrorActionPreference = 'Stop'

$ProductName = 'Infernales'
$AppProcessName = 'infernales-app'
$UninstallKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall'
$InstallDir = Join-Path $env:LOCALAPPDATA $ProductName

# A count, not the entries: Windows PowerShell 5.1 unrolls a one-item result into the item itself.
function Get-InstalledEntryCount {
    if (-not (Test-Path $UninstallKey)) { return 0 }
    $entries = @(Get-ChildItem $UninstallKey | ForEach-Object { Get-ItemProperty $_.PSPath } |
        Where-Object { $_.DisplayName -eq $ProductName })
    return $entries.Count
}

function Wait-Until([scriptblock]$Condition, [int]$Seconds) {
    $deadline = (Get-Date).AddSeconds($Seconds)
    while ((Get-Date) -lt $deadline) {
        if (& $Condition) { return $true }
        Start-Sleep -Milliseconds 500
    }
    return [bool](& $Condition)
}

function Stop-Infernales {
    Get-Process -Name $AppProcessName -ErrorAction SilentlyContinue | Stop-Process -Force
    Wait-Until { -not (Get-Process -Name $AppProcessName -ErrorAction SilentlyContinue) } $TimeoutSeconds | Out-Null
}

function Step([string]$Text) { Write-Host "== $Text" }

$Installer = (Resolve-Path -LiteralPath $Installer).Path
if ((Test-Path $InstallDir) -or (Get-InstalledEntryCount) -gt 0) {
    throw "$ProductName is already installed ($InstallDir). Uninstall it first: this test would remove it."
}
if (Get-Process -Name $AppProcessName -ErrorAction SilentlyContinue) {
    throw "$AppProcessName.exe is already running. Close it first."
}

$dataDir = Join-Path ([IO.Path]::GetTempPath()) ("infernales-smoke-" + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $dataDir | Out-Null
$installed = $false
try {
    Step 'Install (/S, per user)'
    $setup = Start-Process -FilePath $Installer -ArgumentList '/S' -Wait -PassThru
    if ($setup.ExitCode -ne 0) { throw "The installer exited with code $($setup.ExitCode)." }
    $installed = $true
    $exe = Join-Path $InstallDir "$AppProcessName.exe"
    if (-not (Test-Path $exe)) { throw "The installer did not leave $exe." }
    if ((Get-InstalledEntryCount) -ne 1) { throw 'The installer did not register one uninstall entry.' }
    $uninstaller = Join-Path $InstallDir 'uninstall.exe'
    if (-not (Test-Path $uninstaller)) { throw "The installer did not leave $uninstaller." }

    Step "Open with a temporary data folder and wait $AliveSeconds s"
    $previous = $env:INFERNALES_DATA_DIR
    $env:INFERNALES_DATA_DIR = $dataDir
    try { $app = Start-Process -FilePath $exe -PassThru } finally { $env:INFERNALES_DATA_DIR = $previous }
    $hasWindow = Wait-Until { $app.Refresh(); $app.HasExited -or $app.MainWindowHandle -ne 0 } $TimeoutSeconds
    if ($app.HasExited) { throw "The app exited with code $($app.ExitCode) while opening." }
    if (-not $hasWindow) { throw "The app has no window after $TimeoutSeconds s." }
    Start-Sleep -Seconds $AliveSeconds
    $app.Refresh()
    if ($app.HasExited) { throw "The app exited with code $($app.ExitCode) after opening." }
    Write-Host ("   running, window '{0}'" -f $app.MainWindowTitle)

    Step 'Close'
    Stop-Infernales
}
finally {
    Stop-Infernales
    if ($installed) {
        Step 'Uninstall (/S)'
        $uninstallerPath = Join-Path $InstallDir 'uninstall.exe'
        if (Test-Path $uninstallerPath) {
            # The NSIS uninstaller copies itself and returns at once: wait for the result, not for it.
            Start-Process -FilePath $uninstallerPath -ArgumentList '/S' -Wait | Out-Null
        }
        $gone = Wait-Until { (-not (Test-Path $InstallDir)) -and ((Get-InstalledEntryCount) -eq 0) } $TimeoutSeconds
        if (-not $gone) { Write-Error "Uninstalling left $InstallDir or the uninstall entry behind." }
    }
    Remove-Item -LiteralPath $dataDir -Recurse -Force -ErrorAction SilentlyContinue
}

Step 'Check the uninstall'
if (Test-Path $InstallDir) { throw "$InstallDir is still there." }
if ((Get-InstalledEntryCount) -gt 0) { throw 'The uninstall entry is still there.' }
Write-Host 'SMOKE OK: installed, opened, stayed alive, uninstalled clean.'
