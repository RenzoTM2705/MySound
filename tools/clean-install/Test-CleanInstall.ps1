# Prueba de instalación en un Windows limpio (docs/RELEASE.md, "Comprobaciones antes de publicar").
# Se ejecuta DENTRO de Windows Sandbox (lo lanza Start-CleanInstallTest.ps1); no lo ejecutes en tu equipo:
# instala y desinstala MySound en el usuario actual.
#
# Comprueba, sin interacción:
#   - instalación silenciosa por usuario (sin administrador), archivos, acceso directo y entrada de desinstalación;
#   - que el modo silencioso no activa el inicio con Windows (respuesta por defecto "No");
#   - que la app arranca, muestra la isla y crea su configuración;
#   - desinstalación sin borrar datos: quita el programa y el autoarranque y conserva %APPDATA%;
#   - versión portable: datos en .\data\ y nada en %APPDATA%;
#   - SHA256SUMS.txt coincide con los archivos.
# Resultado: results.json y results.txt en la carpeta compartida.
param([string]$Root = "C:\mysound-test")

$ErrorActionPreference = "Stop"
$results = [System.Collections.Generic.List[object]]::new()
function Add-Result([string]$Name, [bool]$Ok, [string]$Detail = "") {
    $results.Add([pscustomobject]@{ name = $Name; ok = $Ok; detail = $Detail })
}
function Save-Results {
    $results | ConvertTo-Json -Depth 3 | Set-Content -Encoding UTF8 "$Root\results.json"
    $results | ForEach-Object { "{0}  {1}  {2}" -f ($(if ($_.ok) { "OK  " } else { "FALLO" })), $_.name, $_.detail } |
        Set-Content -Encoding UTF8 "$Root\results.txt"
}

Add-Type @'
using System; using System.Runtime.InteropServices; using System.Text;
public static class CleanWin {
  public delegate bool EnumProc(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc p, IntPtr l);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  public static bool HasVisible(uint pid, string title) {
    bool found = false;
    EnumWindows((h, x) => { uint p; GetWindowThreadProcessId(h, out p);
      if (p == pid && IsWindowVisible(h)) { var sb = new StringBuilder(128); GetWindowText(h, sb, 128); if (sb.ToString() == title) found = true; }
      return true; }, IntPtr.Zero);
    return found;
  }
}
'@

$runKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run"
$dataDir = Join-Path $env:APPDATA "io.github.renzotm2705.mysound"
$installDir = Join-Path $env:LOCALAPPDATA "MySound"

function Test-App([string]$Exe, [string]$Label) {
    $p = Start-Process $Exe -PassThru
    $shown = $false
    for ($i = 0; $i -lt 30 -and -not $shown; $i++) {
        Start-Sleep -Seconds 1
        $shown = [CleanWin]::HasVisible([uint32]$p.Id, "MySound")
    }
    Add-Result "${Label}: arranca y muestra la isla" $shown "pid $($p.Id)"
    Start-Sleep -Seconds 3
    Get-Process -Name mysound, MySound -ErrorAction SilentlyContinue | Stop-Process -Force
    Start-Sleep -Seconds 2
}

try {
    "Windows: $((Get-CimInstance Win32_OperatingSystem).Caption) $([Environment]::OSVersion.Version)" |
        Set-Content -Encoding UTF8 "$Root\environment.txt"

    # Sumas de comprobación.
    $sums = Get-Content "$Root\SHA256SUMS.txt" | Where-Object { $_ -match '\S' }
    $bad = foreach ($line in $sums) {
        $hash, $name = $line -split '\s+', 2
        $actual = (Get-FileHash (Join-Path $Root $name) -Algorithm SHA256).Hash.ToLower()
        if ($actual -ne $hash) { $name }
    }
    Add-Result "SHA256SUMS coincide" (-not $bad) ($bad -join ", ")

    # Instalación silenciosa (equivale a responder "No" a iniciar con Windows).
    $setup = Get-ChildItem $Root -Filter "*-setup.exe" | Select-Object -First 1
    $proc = Start-Process $setup.FullName -ArgumentList "/S" -PassThru -Wait
    Add-Result "Instalador termina sin error" ($proc.ExitCode -eq 0) "código $($proc.ExitCode)"
    $exe = Join-Path $installDir "mysound.exe"
    Add-Result "Instalado por usuario en %LOCALAPPDATA%\MySound" (Test-Path $exe)
    $uninstall = Get-ChildItem "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall" |
        Where-Object { (Get-ItemProperty $_.PSPath).DisplayName -eq "MySound" } | Select-Object -First 1
    Add-Result "Entrada en Aplicaciones instaladas (HKCU)" ($null -ne $uninstall)
    $lnk = Get-ChildItem (Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs") -Recurse -Filter "MySound.lnk" -ErrorAction SilentlyContinue
    Add-Result "Acceso directo en el menú Inicio" ($null -ne $lnk)
    $run = Get-ItemProperty $runKey -Name MySound -ErrorAction SilentlyContinue
    Add-Result "Sin inicio con Windows tras instalar en silencio" ($null -eq $run)

    Test-App $exe "Instalada"
    Add-Result "Configuración creada en %APPDATA%" (Test-Path (Join-Path $dataDir "settings.json"))

    # Autoarranque activado (como si se hubiera respondido "Sí") para comprobar que la desinstalación lo quita.
    New-ItemProperty $runKey -Name MySound -Value "`"$exe`"" -PropertyType String -Force | Out-Null

    $uninstaller = (Get-ItemProperty $uninstall.PSPath).UninstallString.Trim('"')
    $proc = Start-Process $uninstaller -ArgumentList "/S" -PassThru -Wait
    # El desinstalador de NSIS se copia y termina antes que la copia: se espera a que desaparezca el exe.
    for ($i = 0; $i -lt 30 -and (Test-Path $exe); $i++) { Start-Sleep -Seconds 1 }
    Add-Result "Desinstalación quita el programa" (-not (Test-Path $exe))
    $run = Get-ItemProperty $runKey -Name MySound -ErrorAction SilentlyContinue
    Add-Result "Desinstalación quita el inicio con Windows" ($null -eq $run)
    Add-Result "Desinstalación sin 'borrar datos' conserva la configuración" (Test-Path (Join-Path $dataDir "settings.json"))

    # Portable.
    Remove-Item $dataDir -Recurse -Force -ErrorAction SilentlyContinue
    $zip = Get-ChildItem $Root -Filter "*-portable.zip" | Select-Object -First 1
    $portableRoot = "C:\portable"
    Expand-Archive $zip.FullName $portableRoot -Force
    $pexe = Get-ChildItem $portableRoot -Recurse -Filter "MySound.exe" | Select-Object -First 1
    Add-Result "Portable incluye LICENSE y licencias de terceros" (
        (Test-Path (Join-Path $pexe.DirectoryName "LICENSE")) -and (Test-Path (Join-Path $pexe.DirectoryName "THIRD_PARTY_LICENSES.txt")))
    Test-App $pexe.FullName "Portable"
    Add-Result "Portable guarda los datos en .\data\" (Test-Path (Join-Path $pexe.DirectoryName "data\settings.json"))
    Add-Result "Portable no escribe en %APPDATA%" (-not (Test-Path (Join-Path $dataDir "settings.json")))
}
catch {
    Add-Result "Error inesperado" $false $_.Exception.Message
}
finally {
    Save-Results
    New-Item -ItemType File "$Root\done" -Force | Out-Null
}
