<#
  Spike F1-3 (desechable): mide CPU y RAM del arbol de procesos de la isla (exe + WebView2).
  Uso: .\Measure-Island.ps1 -Mode idle|anim|viz [-Seconds 30] [-Warmup 8] [-Blur 1|0]
#>
param(
  [ValidateSet('idle','anim','viz')] [string]$Mode = 'idle',
  [int]$Seconds = 30,
  [int]$Warmup = 8,
  [string]$Blur = '1',
  [string]$BrowserArgs = '',
  [string]$Mem = '',
  [string]$Exe = (Join-Path $PSScriptRoot '..\src-tauri\target\release\f1-3-window.exe')
)
$ErrorActionPreference = 'Stop'
Add-Type @'
using System; using System.Runtime.InteropServices; using System.Text;
public static class W {
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern int GetWindowThreadProcessId(IntPtr h, out int pid);
}
'@

function Get-Tree([int]$root) {
  $all = Get-CimInstance Win32_Process | Select-Object ProcessId, ParentProcessId, Name
  $ids = [System.Collections.Generic.HashSet[int]]::new(); $null = $ids.Add($root)
  do { $n = $ids.Count; foreach ($p in $all) { if ($ids.Contains([int]$p.ParentProcessId)) { $null = $ids.Add([int]$p.ProcessId) } } } while ($ids.Count -ne $n)
  $ids
}
function Get-Snapshot([int]$root) {
  $procs = Get-Tree $root | ForEach-Object { Get-Process -Id $_ -ErrorAction SilentlyContinue }
  [pscustomobject]@{
    Count = @($procs).Count
    CpuMs = ($procs | ForEach-Object { $_.TotalProcessorTime.TotalMilliseconds } | Measure-Object -Sum).Sum
    PrivateMB = [math]::Round((($procs | Measure-Object PrivateMemorySize64 -Sum).Sum) / 1MB, 1)
    WorkingSetMB = [math]::Round((($procs | Measure-Object WorkingSet64 -Sum).Sum) / 1MB, 1)
    Procs = ($procs | Group-Object ProcessName | ForEach-Object { "$($_.Name) x$($_.Count)" }) -join ', '
  }
}

$fgBefore = [W]::GetForegroundWindow(); $fgPid = 0; $null = [W]::GetWindowThreadProcessId($fgBefore, [ref]$fgPid)
$env:ISLA_MODE = $Mode; $env:ISLA_BLUR = $Blur; $env:ISLA_MEM = $Mem
if ($BrowserArgs) { $env:ISLA_ARGS = $BrowserArgs } else { Remove-Item Env:ISLA_ARGS -ErrorAction SilentlyContinue }
$sw = [Diagnostics.Stopwatch]::StartNew()
$p = Start-Process -FilePath $Exe -PassThru
# Tiempo hasta que la ventana existe (aprox. de arranque en frio hasta visible)
$visibleMs = $null
while ($sw.ElapsedMilliseconds -lt 10000) {
  $p.Refresh(); if ($p.MainWindowHandle -ne 0) { $visibleMs = $sw.ElapsedMilliseconds; break }; Start-Sleep -Milliseconds 25
}
Start-Sleep -Seconds $Warmup
$fgAfter = [W]::GetForegroundWindow(); $fgPid2 = 0; $null = [W]::GetWindowThreadProcessId($fgAfter, [ref]$fgPid2)
$s0 = Get-Snapshot $p.Id; $t0 = Get-Date
Start-Sleep -Seconds $Seconds
$s1 = Get-Snapshot $p.Id; $wall = ((Get-Date) - $t0).TotalMilliseconds
$cores = [Environment]::ProcessorCount
$cpuTotal = ($s1.CpuMs - $s0.CpuMs) / $wall * 100 / $cores
Stop-Process -Id $p.Id -Force
[pscustomobject]@{
  Modo = $Mode; Blur = $Blur; Mem = $Mem; Args = $BrowserArgs; VentanaVisibleMs = $visibleMs
  CpuTotalPct = [math]::Round($cpuTotal, 3); CpuUnNucleoPct = [math]::Round($cpuTotal * $cores, 2)
  PrivadaMB = $s1.PrivateMB; WorkingSetMB = $s1.WorkingSetMB; Procesos = $s1.Count; Detalle = $s1.Procs
  FocoNoRobado = ($fgPid2 -ne $p.Id)
  ExeMB = [math]::Round((Get-Item $Exe).Length / 1MB, 2)
} | Format-List
