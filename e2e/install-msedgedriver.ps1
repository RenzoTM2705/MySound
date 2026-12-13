<#
.SYNOPSIS
  Descarga el msedgedriver de la misma versión que el runtime de WebView2 instalado y comprueba
  que está firmado por Microsoft. Escribe la ruta del ejecutable en la salida.

.EXAMPLE
  $env:MSEDGEDRIVER = .\e2e\install-msedgedriver.ps1 -Destination E:\DevTools\msedgedriver
#>
param(
    [string]$Destination = (Join-Path $env:LOCALAPPDATA "msedgedriver")
)

$ErrorActionPreference = "Stop"
$client = "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"   # Runtime Evergreen de WebView2
$keys = @(
    "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\$client",
    "HKLM:\SOFTWARE\Microsoft\EdgeUpdate\Clients\$client",
    "HKCU:\Software\Microsoft\EdgeUpdate\Clients\$client"
)
$version = $keys | ForEach-Object { (Get-ItemProperty $_ -ErrorAction SilentlyContinue).pv } |
    Where-Object { $_ } | Select-Object -First 1
if (-not $version) { throw "No se encontró el runtime de WebView2." }

$dir = Join-Path $Destination $version
$exe = Join-Path $dir "msedgedriver.exe"
if (-not (Test-Path $exe)) {
    New-Item -ItemType Directory -Force $dir | Out-Null
    $zip = Join-Path $dir "edgedriver_win64.zip"
    Invoke-WebRequest "https://msedgedriver.microsoft.com/$version/edgedriver_win64.zip" -OutFile $zip -UseBasicParsing
    Expand-Archive $zip -DestinationPath $dir -Force
    Remove-Item $zip
}

# Solo se usa si la firma es válida y de Microsoft.
$sig = Get-AuthenticodeSignature $exe
if ($sig.Status -ne "Valid" -or $sig.SignerCertificate.Subject -notmatch "O=Microsoft Corporation") {
    Remove-Item -Recurse -Force $dir
    throw "msedgedriver $version no tiene una firma válida de Microsoft."
}
$exe
