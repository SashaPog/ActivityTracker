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
