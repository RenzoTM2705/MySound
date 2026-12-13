; Ganchos del instalador NSIS de Isla Musical (F10, TRD §9). Los incluye la plantilla de Tauri.
; El valor de autoarranque es el mismo que usa la app (platform/system.rs: RUN_VALUE).

!define ISLA_RUN_KEY "Software\Microsoft\Windows\CurrentVersion\Run"
!define ISLA_RUN_VALUE "IslaMusical"

; Tras instalar: preguntar si iniciar con Windows. No en actualizaciones ni en modo pasivo o
; silencioso (el updater instala sin preguntas y la elección anterior se conserva).
!macro NSIS_HOOK_POSTINSTALL
  ${If} $UpdateMode <> 1
  ${AndIf} $PassiveMode <> 1
    ; 1034/3082: español; el resto, inglés.
    ${If} $LANGUAGE = 1034
    ${OrIf} $LANGUAGE = 3082
      StrCpy $R0 "¿Iniciar Isla Musical al iniciar sesión en Windows?$\r$\n$\r$\nPuedes cambiarlo después en Configuración › Sistema."
    ${Else}
      StrCpy $R0 "Start Isla Musical when you sign in to Windows?$\r$\n$\r$\nYou can change this later in Settings › System."
    ${EndIf}
    ; "No" no toca nada: si ya estaba activado desde la configuración, se respeta.
    MessageBox MB_YESNO|MB_ICONQUESTION "$R0" /SD IDNO IDNO isla_autostart_done
      WriteRegStr HKCU "${ISLA_RUN_KEY}" "${ISLA_RUN_VALUE}" '"$INSTDIR\${MAINBINARYNAME}.exe"'
    isla_autostart_done:
  ${EndIf}
!macroend

; Al desinstalar (no al actualizar): quitar el autoarranque, que apuntaría a un ejecutable borrado.
; Los datos (configuración, temas, registros y caché de WebView2, en %APPDATA% y %LOCALAPPDATA%)
; solo se borran si se marca la casilla de la plantilla de Tauri.
!macro NSIS_HOOK_PREUNINSTALL
  ${If} $UpdateMode <> 1
    DeleteRegValue HKCU "${ISLA_RUN_KEY}" "${ISLA_RUN_VALUE}"
  ${EndIf}
!macroend
