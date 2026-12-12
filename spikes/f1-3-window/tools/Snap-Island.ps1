<#
  Spike F1-3 (desechable): lanza la isla con una configuracion y guarda una captura de la zona superior central.
  Uso: .\Snap-Island.ps1 -Mode viz -Out C:\ruta\captura.png [-BrowserArgs '...'] [-Mem low] [-Blur 1]
#>
param(
  [ValidateSet('idle','anim','viz')] [string]$Mode = 'viz',
  [Parameter(Mandatory)] [string]$Out,
  [string]$BrowserArgs = '',
  [string]$Mem = '',
  [string]$Blur = '1',
  [string]$Exe = (Join-Path $PSScriptRoot '..\src-tauri\target\release\f1-3-window.exe')
)
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class Dpi { [DllImport("user32.dll")] public static extern bool SetProcessDPIAware(); }
'@
$null = [Dpi]::SetProcessDPIAware()
$env:ISLA_MODE = $Mode; $env:ISLA_BLUR = $Blur; $env:ISLA_MEM = $Mem
if ($BrowserArgs) { $env:ISLA_ARGS = $BrowserArgs } else { Remove-Item Env:ISLA_ARGS -ErrorAction SilentlyContinue }
$p = Start-Process -FilePath $Exe -PassThru
Start-Sleep -Seconds 4
$b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$w = 900; $h = 260
$x = $b.X + [int](($b.Width - $w) / 2); $y = $b.Y
$bmp = New-Object System.Drawing.Bitmap $w, $h
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.CopyFromScreen($x, $y, 0, 0, $bmp.Size)
$bmp.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose(); $bmp.Dispose()
Stop-Process -Id $p.Id -Force
"Captura: $Out ($($b.Width)x$($b.Height))"
