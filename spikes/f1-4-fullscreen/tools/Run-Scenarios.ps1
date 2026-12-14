<#
  Spike F1-4 (desechable): ejecuta el detector y lanza escenarios de pantalla completa uno tras otro.
  Guarda el registro del detector y capturas de la zona superior central (para ver si la isla sigue visible).
  Uso: .\Run-Scenarios.ps1 -OutDir C:\ruta [-NoIsland] [-NoEdge]
#>
param(
  [Parameter(Mandatory)] [string]$OutDir,
  [switch]$NoIsland,
  [switch]$NoEdge
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
$spike = Join-Path $root '..\target\release\f1-4-fullscreen.exe'
$island = Join-Path $root '..\..\f1-3-window\src-tauri\target\release\f1-3-window.exe'
New-Item -ItemType Directory -Force $OutDir | Out-Null
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
Add-Type 'using System.Runtime.InteropServices; public static class Dpi4 { [DllImport("user32.dll")] public static extern bool SetProcessDPIAware(); }'
$null = [Dpi4]::SetProcessDPIAware()

function Save-Top([string]$name) {
  $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  $w = 900; $h = 200; $x = $b.X + [int](($b.Width - $w) / 2)
  $bmp = New-Object System.Drawing.Bitmap $w, $h
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.CopyFromScreen($x, $b.Y, 0, 0, $bmp.Size)
  $bmp.Save((Join-Path $OutDir "$name.png"), [System.Drawing.Imaging.ImageFormat]::Png)
  $g.Dispose(); $bmp.Dispose()
}
function Mark([string]$text) { Add-Content (Join-Path $OutDir 'escenarios.log') ("{0:HH:mm:ss.fff} {1}" -f (Get-Date), $text) }

$log = Join-Path $OutDir 'detector.log'
$watch = Start-Process $spike -ArgumentList 'watch', '75' -RedirectStandardOutput $log -PassThru -WindowStyle Hidden
if (-not $NoIsland) {
  $env:ISLA_MODE = 'idle'; $env:ISLA_ARGS = '--enable-features=NetworkServiceInProcess2 --disable-gpu'
  $isl = Start-Process $island -PassThru
}
Start-Sleep 3

foreach ($s in 'maximized', 'borderless', 'exclusive') {
  Mark "inicio $s"
  $p = Start-Process $spike -ArgumentList $s, '7' -RedirectStandardOutput (Join-Path $OutDir "$s.out") -PassThru -WindowStyle Normal
  Start-Sleep 4; Save-Top $s
  $p.WaitForExit(); Mark "fin $s"; Start-Sleep 3
}

if (-not $NoEdge) {
  $edge = "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe"
  $prof = Join-Path $OutDir 'edge-profile'
  Mark 'inicio edge-fullscreen'
  # InPrivate: sin inicio de sesion automatico con la cuenta de Windows; el perfil temporal se borra al final.
  $e = Start-Process $edge -ArgumentList "--user-data-dir=`"$prof`"", '--inprivate', '--no-first-run', '--no-default-browser-check', '--start-fullscreen', 'about:blank' -PassThru
  Start-Sleep 6; Save-Top 'edge-fullscreen'
  Get-CimInstance Win32_Process -Filter "Name='msedge.exe'" | Where-Object { $_.CommandLine -like "*$prof*" } |
    ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
  Start-Sleep 2; Remove-Item -Recurse -Force $prof -ErrorAction SilentlyContinue
  Mark 'fin edge-fullscreen'
}

$watch.WaitForExit()
if ($isl) { Stop-Process -Id $isl.Id -Force -ErrorAction SilentlyContinue }
Get-Content (Join-Path $OutDir 'escenarios.log'); '---'; Get-Content $log; '---'
Get-ChildItem $OutDir -Filter *.out | ForEach-Object { "$($_.BaseName): $(Get-Content $_.FullName -Raw)".Trim() }
