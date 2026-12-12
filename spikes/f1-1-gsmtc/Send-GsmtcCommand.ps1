<#
  Spike F1-1 (desechable): envia un comando GSMTC a una sesion y mide si tuvo efecto.
  Ejecutar en Windows PowerShell 5.1.

  Ejemplos:
    .\Send-GsmtcCommand.ps1 -Match Spotify -Action Pause
    .\Send-GsmtcCommand.ps1 -Match Chrome  -Action Seek -SeekSeconds 30
    .\Send-GsmtcCommand.ps1 -Match Edge    -Action Next
  -Match: subcadena del AUMID (sin distinguir mayusculas). Si hay varias, usa la primera.
#>
param(
  [Parameter(Mandatory)] [string]$Match,
  [Parameter(Mandatory)] [ValidateSet('Play','Pause','Toggle','Next','Previous','Seek')] [string]$Action,
  [double]$SeekSeconds = 30
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$asTaskGeneric = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {
  $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and
  $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' })[0]
function Wait-WinRt($op, [Type]$t) {
  $task = $asTaskGeneric.MakeGenericMethod($t).Invoke($null, @($op)); $null = $task.Wait(5000)
  if (-not $task.IsCompleted) { throw 'Timeout WinRT' }; $task.Result
}
$null = [Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager, Windows.Media.Control, ContentType = WindowsRuntime]
$MgrType = [Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager]
$mgr = Wait-WinRt ($MgrType::RequestAsync()) $MgrType
$s = @($mgr.GetSessions()) | Where-Object { $_.SourceAppUserModelId -like "*$Match*" } | Select-Object -First 1
if (-not $s) { throw "No hay sesion cuyo AUMID contenga '$Match'" }

function Get-Snap { $tl = $s.GetTimelineProperties(); [pscustomobject]@{
  status = "$($s.GetPlaybackInfo().PlaybackStatus)"; pos = [math]::Round($tl.Position.TotalSeconds,1)
  updated = $tl.LastUpdatedTime.ToString('HH:mm:ss.fff') } }

$before = Get-Snap
$sw = [Diagnostics.Stopwatch]::StartNew()
$op = switch ($Action) {
  'Play'     { $s.TryPlayAsync() }
  'Pause'    { $s.TryPauseAsync() }
  'Toggle'   { $s.TryTogglePlayPauseAsync() }
  'Next'     { $s.TrySkipNextAsync() }
  'Previous' { $s.TrySkipPreviousAsync() }
  'Seek'     { $s.TryChangePlaybackPositionAsync([int64]($SeekSeconds * 10000000)) }
}
$accepted = Wait-WinRt $op ([bool])
$ackMs = $sw.ElapsedMilliseconds

# Espera hasta 3 s a que el estado o la posicion cambien
$after = $before; $changedMs = $null
while ($sw.ElapsedMilliseconds -lt 3000) {
  Start-Sleep -Milliseconds 50
  $after = Get-Snap
  if ($after.status -ne $before.status -or [math]::Abs($after.pos - $before.pos) -gt 2 -or $after.updated -ne $before.updated) {
    $changedMs = $sw.ElapsedMilliseconds; break
  }
}
[pscustomobject]@{
  AUMID = $s.SourceAppUserModelId; Accion = $Action; Aceptado = $accepted; AckMs = $ackMs
  Antes = "$($before.status) @ $($before.pos)s"; Despues = "$($after.status) @ $($after.pos)s"
  CambioObservadoMs = $changedMs
} | Format-List
