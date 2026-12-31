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

!define AUTOSTART_MARK "$LOCALAPPDATA\${BUNDLEID}\autostart-on"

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
; After uninstalling with the data kept, a file in the data folder says that it
; was on (`NSIS_HOOK_PREUNINSTALL`).
!macro NSIS_HOOK_POSTINSTALL
  ${If} ${FileExists} "${AUTOSTART_MARK}"
    StrCpy $AutostartBefore "on"
    Delete "${AUTOSTART_MARK}"
  ${EndIf}
  ${If} $AutostartBefore != ""
    WriteRegStr HKCU "${AUTOSTART_KEY}" "${PRODUCTNAME}" "$INSTDIR\${MAINBINARYNAME}.exe --minimized"
  ${EndIf}
!macroend

; Up to 0.7.0 the app was called Activity Tracker, which to Windows is another
; program (task P.4.3). It is taken away before the new one is installed: its
; own uninstaller runs silently, which closes the app and keeps the data; the
; new app takes that over on its first start (`old_folder.rs`). "Start with
; Windows" is taken over here.
!define OLD_NAME "Activity Tracker"
!ifndef OLD_MANUKEY
  !define OLD_MANUKEY "Software\activitytracker"
!endif

!macro NSIS_HOOK_PREINSTALL
  Push $R0
  Push $R1
  ${If} $AutostartBefore == ""
    ReadRegStr $AutostartBefore HKCU "${AUTOSTART_KEY}" "${OLD_NAME}"
  ${EndIf}
  ReadRegStr $R0 HKCU "${WINDOWSUNINSTKEY}\${OLD_NAME}" "InstallLocation"
  ${If} $R0 != ""
    StrCpy $R0 $R0 -1 1 ; it is in quotes
    ${If} ${FileExists} "$R0\uninstall.exe"
      ClearErrors
      ExecWait '"$R0\uninstall.exe" /S _?=$R0' $R1
      ${If} ${Errors}
      ${OrIf} $R1 <> 0
        ${IfNot} ${Silent}
          MessageBox MB_ICONSTOP "${OLD_NAME} (the old name of ${PRODUCTNAME}) could not be removed. Quit it from the tray and run this setup again. Your data is safe."
        ${EndIf}
        Abort
      ${EndIf}
      ; Started this way, the uninstaller cannot delete itself.
      Delete "$R0\uninstall.exe"
      RMDir "$R0"
    ${EndIf}
    DeleteRegKey HKCU "${WINDOWSUNINSTKEY}\${OLD_NAME}"
    DeleteRegKey HKCU "${OLD_MANUKEY}\${OLD_NAME}"
    DeleteRegKey /ifempty HKCU "${OLD_MANUKEY}"
  ${EndIf}
  Pop $R1
  Pop $R0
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
!define HOST_NAME "com.hourprint.host"

!macro NSIS_HOOK_PREUNINSTALL
  Push $R0
  ReadRegStr $R0 HKCU "${AUTOSTART_KEY}" "${PRODUCTNAME}"
  Delete "${AUTOSTART_MARK}"
  ${If} $R0 != ""
    ClearErrors
    FileOpen $R0 "${AUTOSTART_MARK}" w
    ${IfNot} ${Errors}
      FileClose $R0
    ${EndIf}
  ${EndIf}
  Pop $R0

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
