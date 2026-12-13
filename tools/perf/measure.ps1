<#
.SYNOPSIS
  Mide CPU y memoria de Isla Musical (TRD §6.3): el proceso principal y todos sus WebView2.

.DESCRIPTION
  Suma el tiempo de CPU de todo el árbol de procesos durante -Seconds y lo divide entre el
  tiempo real y el número de núcleos lógicos (igual que el Administrador de tareas). La memoria
  es el working set privado sumado al final de la medición. Solo lee contadores: no toca la app.

.EXAMPLE
  .\tools\perf\measure.ps1 -Seconds 60
  .\tools\perf\measure.ps1 -ProcessId 1234 -Seconds 30 -PerProcess
#>
param(
    [int]$ProcessId,
    [int]$Seconds = 60,
    [switch]$PerProcess
)

$ErrorActionPreference = "Stop"

if (-not $ProcessId) {
    $main = Get-Process -Name "isla-musical" -ErrorAction SilentlyContinue | Select-Object -First 1
    if (-not $main) { throw "Isla Musical no está en ejecución." }
    $ProcessId = $main.Id
}

function Get-Tree([int]$Root) {
    $all = Get-CimInstance Win32_Process -Property ProcessId, ParentProcessId, Name
    $ids = [System.Collections.Generic.HashSet[int]]::new()
    [void]$ids.Add($Root)
    do {
        $added = $false
        foreach ($p in $all) {
            if ($ids.Contains([int]$p.ParentProcessId) -and $ids.Add([int]$p.ProcessId)) { $added = $true }
        }
    } while ($added)
    $all | Where-Object { $ids.Contains([int]$_.ProcessId) }
}

function Get-Sample($Tree) {
    $sample = @{}
    foreach ($p in $Tree) {
        $proc = Get-Process -Id $p.ProcessId -ErrorAction SilentlyContinue
        if ($proc) { $sample[[int]$p.ProcessId] = $proc.TotalProcessorTime.TotalMilliseconds }
    }
    $sample
}

# Tipo de proceso de WebView2 (--type=renderer, gpu-process, utility…).
function Get-Kind($p) {
    $cmd = (Get-CimInstance Win32_Process -Filter "ProcessId = $($p.ProcessId)" -Property CommandLine).CommandLine
    if ($cmd -match "--type=([\w-]+)") { "$($p.Name) ($($Matches[1]))" } else { $p.Name }
}

$tree = Get-Tree $ProcessId
$cores = [Environment]::ProcessorCount
$start = Get-Sample $tree
$clock = [Diagnostics.Stopwatch]::StartNew()
Start-Sleep -Seconds $Seconds
$end = Get-Sample $tree
$elapsed = $clock.Elapsed.TotalMilliseconds

$rows = foreach ($p in $tree) {
    $id = [int]$p.ProcessId
    if (-not ($start.ContainsKey($id) -and $end.ContainsKey($id))) { continue }
    $proc = Get-Process -Id $id -ErrorAction SilentlyContinue
    if (-not $proc) { continue }
    [pscustomobject]@{
        Process   = Get-Kind $p
        Pid       = $id
        CpuPct    = [math]::Round(100 * ($end[$id] - $start[$id]) / $elapsed / $cores, 2)
        PrivateMB = [math]::Round($proc.PrivateMemorySize64 / 1MB, 1)
    }
}

if ($PerProcess) { $rows | Sort-Object CpuPct -Descending | Format-Table -AutoSize | Out-String | Write-Output }
$cpu = ($rows | Measure-Object CpuPct -Sum).Sum
$mem = ($rows | Measure-Object PrivateMB -Sum).Sum
Write-Output ("CPU media {0:N2} % ({1} s, {2} núcleos) · memoria privada {3:N0} MB · {4} procesos" -f $cpu, $Seconds, $cores, $mem, @($rows).Count)
