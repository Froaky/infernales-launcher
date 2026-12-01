<#
.SYNOPSIS
  Measures the memory and the CPU of Infernales while its window is open and idle.

.DESCRIPTION
  Adds up the PRIVATE memory of infernales-app.exe and of the msedgewebview2.exe processes that
  belong to it (the ones with "org.infernales.launcher" in their command line), then measures
  how much CPU they use over a time window. Compare the result with the budgets of
  docs/RENDIMIENTO.md (150 MB with the window open and no game).

  Why private memory: the "working set" counts the pages that WebView2 processes share more than
  once, so adding it up inflates the total (352 MB on 2026-12-01 against about half that in
  private memory). "Working set - private" is the number Task Manager shows in its Memory
  column. Private bytes (committed memory) is shown too, because it is what the system has to
  back.

  Open the app first and let it sit idle for a few seconds. Nothing is changed or started here.
  To measure an installed copy without touching your own data, start it like this:

    $env:INFERNALES_DATA_DIR = "$env:TEMP\infernales-measure"
    Start-Process "$env:LOCALAPPDATA\Infernales\infernales-app.exe"

.PARAMETER Seconds
  Length of the CPU measurement window. Default: 10.

.PARAMETER BudgetMb
  Budget for the private memory total, in MB. Default: 150 (docs/RENDIMIENTO.md).

.EXAMPLE
  powershell -NoProfile -ExecutionPolicy Bypass -File scripts/measure-memory.ps1

.EXAMPLE
  powershell -NoProfile -ExecutionPolicy Bypass -File scripts/measure-memory.ps1 -Seconds 30
#>
param(
    [int]$Seconds = 10,
    [int]$BudgetMb = 150
)

$ErrorActionPreference = 'Stop'

$AppProcessName = 'infernales-app'
$WebViewProcessName = 'msedgewebview2.exe'
$AppIdentifier = 'org.infernales.launcher'
$BytesPerMb = 1MB

function Get-InfernalesProcessIds {
    $ids = @(Get-Process -Name $AppProcessName -ErrorAction SilentlyContinue | ForEach-Object { $_.Id })
    $webViews = Get-CimInstance Win32_Process -Filter "Name = '$WebViewProcessName'" |
        Where-Object { $_.CommandLine -and $_.CommandLine.Contains($AppIdentifier) }
    $ids += @($webViews | ForEach-Object { [int]$_.ProcessId })
    return $ids
}

function Get-ProcessMemory([int[]]$ProcessIds) {
    foreach ($processId in $ProcessIds) {
        $counters = Get-CimInstance Win32_PerfFormattedData_PerfProc_Process -Filter "IDProcess = $processId" -ErrorAction SilentlyContinue
        $process = Get-Process -Id $processId -ErrorAction SilentlyContinue
        if ($counters -and $process) {
            [pscustomobject]@{
                Id             = $processId
                Name           = $process.ProcessName
                PrivateSetMb   = [math]::Round($counters.WorkingSetPrivate / $BytesPerMb, 1)
                PrivateBytesMb = [math]::Round($process.PrivateMemorySize64 / $BytesPerMb, 1)
                WorkingSetMb   = [math]::Round($process.WorkingSet64 / $BytesPerMb, 1)
            }
        }
    }
}

function Get-CpuSeconds([int[]]$ProcessIds) {
    $seconds = @{}
    foreach ($processId in $ProcessIds) {
        $process = Get-Process -Id $processId -ErrorAction SilentlyContinue
        if ($process) { $seconds[$processId] = $process.TotalProcessorTime.TotalSeconds }
    }
    return $seconds
}

$processIds = @(Get-InfernalesProcessIds)
if (-not ($processIds | Where-Object { (Get-Process -Id $_ -ErrorAction SilentlyContinue).ProcessName -eq $AppProcessName })) {
    Write-Error "$AppProcessName.exe is not running. Open Infernales and let it sit idle, then run this again."
}

$cpuBefore = Get-CpuSeconds $processIds
$memory = @(Get-ProcessMemory $processIds)
Start-Sleep -Seconds $Seconds
$cpuAfter = Get-CpuSeconds $processIds

$memory | Sort-Object -Property PrivateSetMb -Descending | Format-Table -AutoSize Id, Name, PrivateSetMb, PrivateBytesMb, WorkingSetMb

$app = $memory | Where-Object { $_.Name -eq $AppProcessName } | Measure-Object -Property PrivateSetMb -Sum
$webViews = $memory | Where-Object { $_.Name -ne $AppProcessName } | Measure-Object -Property PrivateSetMb -Sum
$privateSet = ($memory | Measure-Object -Property PrivateSetMb -Sum).Sum
$privateBytes = ($memory | Measure-Object -Property PrivateBytesMb -Sum).Sum
$workingSet = ($memory | Measure-Object -Property WorkingSetMb -Sum).Sum

# CPU: seconds of processor time used by the processes that were alive at both ends.
$cpuUsed = 0.0
foreach ($processId in $cpuAfter.Keys) {
    if ($cpuBefore.ContainsKey($processId)) { $cpuUsed += $cpuAfter[$processId] - $cpuBefore[$processId] }
}
$cores = [Environment]::ProcessorCount
$percentOfOneCore = 100 * $cpuUsed / $Seconds
$lost = $processIds.Count - $cpuAfter.Count

'Processes:                      {0} ({1} infernales-app, {2} WebView2)' -f $memory.Count, $app.Count, $webViews.Count
'Private memory (total):         {0:N1} MB   <- compare with the budget' -f $privateSet
'  infernales-app:               {0:N1} MB' -f $app.Sum
'  WebView2:                     {0:N1} MB' -f $webViews.Sum
'Private bytes (committed):      {0:N1} MB' -f $privateBytes
'Working set (shared counted n times, do not use): {0:N1} MB' -f $workingSet
'CPU in {0} s:                    {1:N2} s of processor time = {2:N2}% of one core ({3:N3}% of {4} cores)' -f $Seconds, $cpuUsed, $percentOfOneCore, ($percentOfOneCore / $cores), $cores
if ($lost -gt 0) { "Note: $lost process(es) ended during the window and are not in the CPU figure." }

if ($privateSet -le $BudgetMb) {
    'Verdict: within the {0} MB budget.' -f $BudgetMb
} else {
    'Verdict: OVER the {0} MB budget by {1:N1} MB.' -f $BudgetMb, ($privateSet - $BudgetMb)
}
