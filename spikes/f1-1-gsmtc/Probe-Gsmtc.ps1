<#
  Spike F1-1 (desechable): que expone Windows GSMTC de cada reproductor.
  Ejecutar en Windows PowerShell 5.1 (powershell.exe), no en pwsh 7 (sin proyeccion WinRT).

  Uso:
    .\Probe-Gsmtc.ps1                    # instantanea
    .\Probe-Gsmtc.ps1 -WatchSeconds 10   # ademas muestrea la linea de tiempo cada segundo

  Privacidad: el JSON guardado NO incluye titulos/artistas, solo si existen y su longitud.
  Con -ShowTitles se muestran en consola (no se guardan).
#>
param(
  [int]$WatchSeconds = 0,
  [switch]$ShowTitles,
  [string]$OutDir = (Join-Path $PSScriptRoot 'results')
)

$ErrorActionPreference = 'Stop'
if ($PSVersionTable.PSEdition -ne 'Desktop') { throw 'Usa Windows PowerShell 5.1 (powershell.exe).' }

Add-Type -AssemblyName System.Runtime.WindowsRuntime
$asTaskGeneric = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {
  $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and
  $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' })[0]

function Wait-WinRt($op, [Type]$resultType) {
  $task = $asTaskGeneric.MakeGenericMethod($resultType).Invoke($null, @($op))
  $null = $task.Wait(5000)
  if (-not $task.IsCompleted) { throw 'Timeout WinRT (5 s)' }
  $task.Result
}

$null = [Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager, Windows.Media.Control, ContentType = WindowsRuntime]
$null = [Windows.Storage.Streams.IRandomAccessStreamWithContentType, Windows.Storage.Streams, ContentType = WindowsRuntime]
$MgrType   = [Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager]
$PropsType = [Windows.Media.Control.GlobalSystemMediaTransportControlsSessionMediaProperties]
$StreamType = [Windows.Storage.Streams.IRandomAccessStreamWithContentType]

$sw = [Diagnostics.Stopwatch]::StartNew()
$mgr = Wait-WinRt ($MgrType::RequestAsync()) $MgrType
$managerMs = $sw.ElapsedMilliseconds

$current = $mgr.GetCurrentSession()
$currentId = if ($current) { $current.SourceAppUserModelId } else { $null }

$report = [ordered]@{
  timestamp      = (Get-Date).ToString('s')
  osBuild        = [Environment]::OSVersion.Version.ToString()
  managerMs      = $managerMs
  currentSession = $currentId
  sessions       = @()
}

$sessions = @($mgr.GetSessions())
$i = 0
foreach ($s in $sessions) {
  $i++
  $sw.Restart()
  $props = $null; $propsError = $null
  try { $props = Wait-WinRt ($s.TryGetMediaPropertiesAsync()) $PropsType } catch { $propsError = $_.Exception.Message }
  $propsMs = $sw.ElapsedMilliseconds

  $thumb = [ordered]@{ present = $false }
  if ($props -and $props.Thumbnail) {
    $thumb.present = $true
    try {
      $sw.Restart()
      $stream = Wait-WinRt ($props.Thumbnail.OpenReadAsync()) $StreamType
      $thumb.openMs = $sw.ElapsedMilliseconds
      $net = [System.IO.WindowsRuntimeStreamExtensions]::AsStreamForRead($stream)
      $ms = New-Object System.IO.MemoryStream
      $net.CopyTo($ms)
      $bytes = $ms.ToArray()
      $thumb.bytes = $bytes.Length
      $thumb.contentType = if ($bytes.Length -ge 4 -and $bytes[0] -eq 0x89 -and $bytes[1] -eq 0x50) { 'png' } elseif ($bytes.Length -ge 3 -and $bytes[0] -eq 0xFF -and $bytes[1] -eq 0xD8) { 'jpeg' } else { 'otro' }
      try {
        Add-Type -AssemblyName System.Drawing
        $img = [System.Drawing.Image]::FromStream((New-Object System.IO.MemoryStream(,$bytes)))
        $thumb.width = $img.Width; $thumb.height = $img.Height; $img.Dispose()
      } catch { }
      $thumb.readMs = $sw.ElapsedMilliseconds
      $net.Dispose(); $ms.Dispose()
    } catch { $thumb.error = $_.Exception.Message }
  }

  $pb = $s.GetPlaybackInfo()
  $c = $pb.Controls
  $tl = $s.GetTimelineProperties()

  if ($ShowTitles -and $props) {
    Write-Host ("[{0}] {1} - {2} / {3}" -f $i, $s.SourceAppUserModelId, $props.Title, $props.Artist) -ForegroundColor Cyan
  }

  $report.sessions += [ordered]@{
    index        = $i
    aumid        = $s.SourceAppUserModelId
    isCurrent    = ($s.SourceAppUserModelId -eq $currentId)
    propsMs      = $propsMs
    propsError   = $propsError
    metadata     = [ordered]@{
      titleLen     = if ($props) { "$($props.Title)".Length } else { 0 }
      artistLen    = if ($props) { "$($props.Artist)".Length } else { 0 }
      albumLen     = if ($props) { "$($props.AlbumTitle)".Length } else { 0 }
      albumArtistLen = if ($props) { "$($props.AlbumArtist)".Length } else { 0 }
      trackNumber  = if ($props) { $props.TrackNumber } else { $null }
      playbackType = if ($props -and $props.PlaybackType) { "$($props.PlaybackType.Value)" } else { $null }
      genresCount  = if ($props -and $props.Genres) { @($props.Genres).Count } else { 0 }
    }
    thumbnail    = $thumb
    playback     = [ordered]@{
      status       = "$($pb.PlaybackStatus)"
      type         = if ($pb.PlaybackType) { "$($pb.PlaybackType.Value)" } else { $null }
      shuffle      = if ($pb.IsShuffleActive -ne $null) { $pb.IsShuffleActive.Value } else { $null }
      repeat       = if ($pb.AutoRepeatMode -ne $null) { "$($pb.AutoRepeatMode.Value)" } else { $null }
      rate         = if ($pb.PlaybackRate -ne $null) { $pb.PlaybackRate.Value } else { $null }
    }
    controls     = [ordered]@{
      play = $c.IsPlayEnabled; pause = $c.IsPauseEnabled; playPauseToggle = $c.IsPlayPauseToggleEnabled
      stop = $c.IsStopEnabled; next = $c.IsNextEnabled; previous = $c.IsPreviousEnabled
      seek = $c.IsPlaybackPositionEnabled; shuffle = $c.IsShuffleEnabled; repeat = $c.IsRepeatEnabled
      rate = $c.IsPlaybackRateEnabled; fastForward = $c.IsFastForwardEnabled; rewind = $c.IsRewindEnabled
      channelUp = $c.IsChannelUpEnabled; record = $c.IsRecordEnabled
    }
    timeline     = [ordered]@{
      startS = $tl.StartTime.TotalSeconds; endS = $tl.EndTime.TotalSeconds
      positionS = [math]::Round($tl.Position.TotalSeconds, 2)
      minSeekS = $tl.MinSeekTime.TotalSeconds; maxSeekS = $tl.MaxSeekTime.TotalSeconds
      lastUpdated = $tl.LastUpdatedTime.ToString('o')
    }
    timelineSamples = @()
  }
}

if ($WatchSeconds -gt 0 -and $sessions.Count -gt 0) {
  Write-Host "Muestreando linea de tiempo durante $WatchSeconds s..."
  for ($t = 0; $t -lt $WatchSeconds; $t++) {
    Start-Sleep -Seconds 1
    for ($k = 0; $k -lt $sessions.Count; $k++) {
      $tl = $sessions[$k].GetTimelineProperties()
      $report.sessions[$k].timelineSamples += [ordered]@{
        t = $t + 1
        positionS = [math]::Round($tl.Position.TotalSeconds, 2)
        lastUpdated = $tl.LastUpdatedTime.ToString('o')
        status = "$($sessions[$k].GetPlaybackInfo().PlaybackStatus)"
      }
    }
  }
}

$null = New-Item -ItemType Directory -Force -Path $OutDir
$file = Join-Path $OutDir ("gsmtc-{0}.json" -f (Get-Date -Format 'yyyyMMdd-HHmmss'))
$report | ConvertTo-Json -Depth 8 | Out-File -FilePath $file -Encoding utf8

Write-Host ("Gestor: {0} ms | Sesiones: {1} | Actual: {2}" -f $managerMs, $sessions.Count, $currentId)
$report.sessions | ForEach-Object {
  [pscustomobject]@{
    '#' = $_.index; AUMID = $_.aumid; Estado = $_.playback.status
    Meta = ($_.metadata.titleLen -gt 0); Portada = $_.thumbnail.present
    Play = $_.controls.play; Pausa = $_.controls.pause; Sig = $_.controls.next; Ant = $_.controls.previous
    Seek = $_.controls.seek; FinS = $_.timeline.endS; PosS = $_.timeline.positionS; Ms = $_.propsMs
  }
} | Format-Table -AutoSize
Write-Host "Resultado: $file"
