; "Start with Windows" survives an upgrade (task F.1.2, SPEC §9.11).
;
; The wizard's default on an upgrade, "Uninstall before installing", runs the
; old version's uninstaller without /UPDATE, and that deletes the Run value.
; So the installer looks before its first page and writes the value back
; after installing. Off stays off: without a value nothing is written.
; `scripts/installer-hooks.mjs` tests this (part of `pnpm release:check`).

; The test gives another key, so that it never touches the real one.
!ifndef AUTOSTART_KEY
  !define AUTOSTART_KEY "Software\Microsoft\Windows\CurrentVersion\Run"
!endif

Var AutostartBefore
!define MUI_CUSTOMFUNCTION_GUIINIT RememberAutostart

; Tauri includes this file before it defines PRODUCTNAME. This hook is the one
; it expands after that and before the languages, where MUI takes the function.
!macro NSIS_HOOK_PREFINISHPAGE
  Function RememberAutostart
    ReadRegStr $AutostartBefore HKCU "${AUTOSTART_KEY}" "${PRODUCTNAME}"
  FunctionEnd
!macroend

; The path is written anew: the folder may have changed. The argument is
; `autostart::MINIMIZED_ARG` (a test there compares).
!macro NSIS_HOOK_POSTINSTALL
  ${If} $AutostartBefore != ""
    WriteRegStr HKCU "${AUTOSTART_KEY}" "${PRODUCTNAME}" "$INSTDIR\${MAINBINARYNAME}.exe --minimized"
  ${EndIf}
!macroend

; Uninstalling takes the browser connection with it (task P.4, SPEC §7.1):
; the registry keys that lead a browser to the native host (a test in
; `tracker-browser` compares them with its list), then the copies of the host
; that a browser still runs, which would lock the data folder that the page
; "Delete the application data" removes. An upgrade that runs the old
; uninstaller loses nothing: the app registers itself on every start.
!ifndef HOST_ROOT
  !define HOST_ROOT "Software"
!endif
!define HOST_NAME "com.activitytracker.host"

!macro NSIS_HOOK_PREUNINSTALL
  DeleteRegKey HKCU "${HOST_ROOT}\Google\Chrome\NativeMessagingHosts\${HOST_NAME}"
  DeleteRegKey HKCU "${HOST_ROOT}\Microsoft\Edge\NativeMessagingHosts\${HOST_NAME}"
  DeleteRegKey HKCU "${HOST_ROOT}\BraveSoftware\Brave-Browser\NativeMessagingHosts\${HOST_NAME}"
  DeleteRegKey HKCU "${HOST_ROOT}\Vivaldi\NativeMessagingHosts\${HOST_NAME}"
  DeleteRegKey HKCU "${HOST_ROOT}\Chromium\NativeMessagingHosts\${HOST_NAME}"

  Push $R0
  Push $R1
  FindFirst $R0 $R1 "$LOCALAPPDATA\${BUNDLEID}\native-host\native-host-*.exe"
  ${DoWhile} $R1 != ""
    nsis_tauri_utils::KillProcessCurrentUser "$R1"
    Pop $R1
    FindNext $R0 $R1
  ${Loop}
  FindClose $R0
  Sleep 500 ; until Windows lets go of the files
  Pop $R1
  Pop $R0
!macroend
