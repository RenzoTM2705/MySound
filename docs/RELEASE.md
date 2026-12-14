# Publicar una versión

Guía de F10 (TRD §9, D-18, D-24, D-35). El flujo `.github/workflows/release.yml` hace el trabajo; aquí están los pasos que solo puede hacer quien mantiene el proyecto.

## 1. Clave de firma de las actualizaciones (una sola vez)

Las actualizaciones se firman con minisign. La app lleva la clave **pública** (`plugins.updater.pubkey` en `src-tauri/tauri.conf.json`) y solo instala paquetes firmados con la **privada**, que nunca entra en el repositorio.

1. Crear el par de claves, con contraseña, en una carpeta fuera del repositorio:
   ```powershell
   pnpm tauri signer generate -w "$env:USERPROFILE\.tauri\mysound.key"
   ```
2. Guardar una copia de `mysound.key` y de la contraseña fuera del equipo (gestor de contraseñas). **Si se pierden, las versiones instaladas no podrán actualizarse automáticamente nunca más**: habría que publicar una con clave nueva y pedir a todos que la instalen a mano.
3. Subir la privada y su contraseña como secretos del repositorio (GitHub → Settings → Secrets and variables → Actions):
   - `TAURI_SIGNING_PRIVATE_KEY`: el contenido de `mysound.key`;
   - `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`: la contraseña.
   Con la CLI de GitHub, sin que el valor pase por la terminal:
   ```powershell
   Get-Content "$env:USERPROFILE\.tauri\mysound.key" -Raw | gh secret set TAURI_SIGNING_PRIVATE_KEY -R RenzoTM2705/MySound
   ```
   ```powershell
   gh secret set TAURI_SIGNING_PRIVATE_KEY_PASSWORD -R RenzoTM2705/MySound
   ```
   (el segundo comando pide la contraseña sin mostrarla).
4. Copiar el contenido de `mysound.key.pub` (es público) en `plugins.updater.pubkey` de `src-tauri/tauri.conf.json`, en una rama `feat/` como cualquier cambio.

Sin clave pública la app no busca actualizaciones (Configuración → Actualizaciones lo indica).

## 2. Publicar

1. En `develop`:
   - subir la versión en `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` y `package.json`;
   - en `CHANGELOG.md`, poner la fecha a la sección de la versión (será la nota de la release; sin ella el flujo falla);
   - si cambiaron las dependencias, regenerar `THIRD_PARTY_LICENSES.txt` (`node tools/third-party-licenses.mjs`; el CI lo comprueba).
2. Crear y subir la etiqueta: `git tag v0.2.0` y `git push origin v0.2.0`.
3. El flujo **Release** comprueba que la etiqueta coincide con la versión y que existen la clave pública y el secreto. Después compila el instalador firmado y crea un **borrador** de release con:
   - `MySound_<v>_x64-setup.exe` y su `.sig`;
   - `MySound_<v>_x64-portable.zip` (el ejecutable con el marcador `portable`, `LICENSE` y `THIRD_PARTY_LICENSES.txt`);
   - `latest.json` (lo que consulta el updater);
   - `SHA256SUMS.txt`.
4. Revisar el borrador (las notas salen de `CHANGELOG.md`) y publicarlo. Las apps instaladas lo verán en su siguiente comprobación (al arrancar y una vez al día).

`latest.json` apunta a `releases/latest/download/`: solo cuenta la última release publicada, nunca un borrador ni una prerelease.

## Comprobaciones antes de publicar (PRD §8, VMs limpias Win10 22H2 y Win11)

Automatizado en Windows Sandbox (Windows limpio y desechable, sin red): `tools/clean-install/Start-CleanInstallTest.ps1` instala en silencio, comprueba archivos, acceso directo, entrada de desinstalación, que no se activa el autoarranque, que la app arranca y crea su configuración, desinstala (quita el programa y el autoarranque y conserva los datos), prueba la portable y verifica `SHA256SUMS.txt`. Sandbox usa la misma versión de Windows que el equipo: Windows 10 sigue necesitando una VM. A mano quedan responder "Sí" a la pregunta de autoarranque, la casilla "borrar datos", la actualización desde una versión anterior y la firma alterada.


- Instalar sin permisos de administrador; responder Sí y No a "Iniciar con Windows" y comprobar `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\MySound`.
- Actualizar desde la versión anterior: sin preguntas, se conserva la configuración y el autoarranque.
- Una firma inválida (alterar un byte del instalador o del `.sig`) se rechaza sin instalar nada.
- Desinstalar con y sin "borrar datos de la app": sin la casilla quedan `%APPDATA%\io.github.renzotm2705.mysound` y `%LOCALAPPDATA%\…`; el autoarranque se quita siempre.
- Portable: descomprimir, arrancar, comprobar que los datos van a `.\data\` y que "Actualizaciones" solo ofrece abrir la página de descarga.
- `SHA256SUMS.txt` coincide con los archivos descargados (`Get-FileHash`).

## Firma de código (Authenticode)

Hasta tenerla, Windows SmartScreen avisa al abrir el instalador ("Windows protegió tu PC" → Más información → Ejecutar de todas formas). Está previsto solicitar la firma gratuita de SignPath Foundation después de publicar la primera versión (D-24).
