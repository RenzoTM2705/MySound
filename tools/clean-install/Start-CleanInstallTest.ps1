# Lanza la prueba de instalación limpia en Windows Sandbox y muestra el resultado.
#
# Requisitos: Windows 10/11 Pro o Enterprise con Windows Sandbox activado (una vez, como administrador,
# y reiniciar):
#   Enable-WindowsOptionalFeature -Online -FeatureName Containers-DisposableClientVM -All
#
# Uso, desde la raíz del repositorio y tras `pnpm tauri build`:
#   powershell -ExecutionPolicy Bypass -File tools\clean-install\Start-CleanInstallTest.ps1
# Con los archivos de una release descargada (instalador, zip portable y SHA256SUMS.txt en una carpeta):
#   ... -FromFolder C:\ruta\a\la\release
#
# Windows Sandbox es un Windows limpio y desechable: al cerrarse se borra todo lo que se instaló dentro.
param(
    [string]$FromFolder,
    [int]$TimeoutMinutes = 15
)

$ErrorActionPreference = "Stop"
$repo = Resolve-Path (Join-Path $PSScriptRoot "..\..")
$sandboxExe = Join-Path $env:SystemRoot "System32\WindowsSandbox.exe"
if (-not (Test-Path $sandboxExe)) {
    throw "Windows Sandbox no está activado. Actívalo como administrador y reinicia: Enable-WindowsOptionalFeature -Online -FeatureName Containers-DisposableClientVM -All"
}

$work = Join-Path $env:TEMP "mysound-clean-install"
Remove-Item $work -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory $work | Out-Null

if ($FromFolder) {
    Copy-Item (Join-Path $FromFolder "*-setup.exe"), (Join-Path $FromFolder "*-portable.zip"), (Join-Path $FromFolder "SHA256SUMS.txt") $work
} else {
    # Igual que .github/workflows/release.yml, pero con la compilación local.
    $conf = Get-Content (Join-Path $repo "src-tauri\tauri.conf.json") -Raw | ConvertFrom-Json
    $v = $conf.version
    $setup = Join-Path $repo "src-tauri\target\release\bundle\nsis\MySound_${v}_x64-setup.exe"
    if (-not (Test-Path $setup)) { throw "Falta $setup. Ejecuta antes: pnpm tauri build" }
    Copy-Item $setup $work
    $p = New-Item -ItemType Directory -Force (Join-Path $work "portable\MySound")
    Copy-Item (Join-Path $repo "src-tauri\target\release\mysound.exe") (Join-Path $p "MySound.exe")
    New-Item -ItemType File (Join-Path $p "portable") | Out-Null
    Copy-Item (Join-Path $repo "LICENSE"), (Join-Path $repo "THIRD_PARTY_LICENSES.txt") $p
    Compress-Archive -Path $p -DestinationPath (Join-Path $work "MySound_${v}_x64-portable.zip")
    Remove-Item (Join-Path $work "portable") -Recurse -Force
    Get-ChildItem $work -File | Sort-Object Name | ForEach-Object {
        "$((Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower())  $($_.Name)"
    } | Set-Content -Encoding ASCII (Join-Path $work "SHA256SUMS.txt")
}
Copy-Item (Join-Path $PSScriptRoot "Test-CleanInstall.ps1") $work

$wsb = Join-Path $env:TEMP "mysound-clean-install.wsb"
@"
<Configuration>
  <Networking>Disable</Networking>
  <MappedFolders>
    <MappedFolder>
      <HostFolder>$work</HostFolder>
      <SandboxFolder>C:\mysound-test</SandboxFolder>
      <ReadOnly>false</ReadOnly>
    </MappedFolder>
  </MappedFolders>
  <LogonCommand>
    <Command>powershell.exe -NoProfile -ExecutionPolicy Bypass -File C:\mysound-test\Test-CleanInstall.ps1</Command>
  </LogonCommand>
</Configuration>
"@ | Set-Content -Encoding UTF8 $wsb

Write-Host "Abriendo Windows Sandbox (sin red). La prueba tarda unos minutos; no hace falta tocar nada."
Start-Process $sandboxExe -ArgumentList "`"$wsb`""
$deadline = (Get-Date).AddMinutes($TimeoutMinutes)
while (-not (Test-Path (Join-Path $work "done"))) {
    if ((Get-Date) -gt $deadline) { throw "La prueba no terminó en $TimeoutMinutes minutos (carpeta: $work)" }
    Start-Sleep -Seconds 5
}
Get-Process WindowsSandbox, WindowsSandboxClient, WindowsSandboxRemoteSession -ErrorAction SilentlyContinue | Stop-Process -Force
Remove-Item $wsb -ErrorAction SilentlyContinue

Get-Content (Join-Path $work "environment.txt")
Get-Content (Join-Path $work "results.txt")
$failed = @(Get-Content (Join-Path $work "results.json") -Raw | ConvertFrom-Json | Where-Object { -not $_.ok })
if ($failed.Count -gt 0) { exit 1 }
