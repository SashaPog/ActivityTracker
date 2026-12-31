// @ts-check
// Runs the installer hooks (`src-tauri/nsis/hooks.nsh`) in a small installer of
// their own, against registry keys and a data folder of its own: what an
// upgrade does to "Start with Windows" (task F.1.2), and what uninstalling
// does to the browser connection, and how Activity Tracker, the app's old
// name, is replaced (task P.4). Used by `check-release.mjs`,
// after a build, which is when NSIS is there.
import { spawn, spawnSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const hooks = resolve(
  import.meta.dirname,
  "..",
  "src-tauri",
  "nsis",
  "hooks.nsh",
);
const localData = process.env.LOCALAPPDATA ?? "";
const makensis = join(localData, "tauri", "NSIS-3.13", "makensis.exe");
const plugins = join(
  localData,
  "tauri",
  "NSIS-plugins",
  "nsis_tauri_utils-0.6.1",
  "Plugins",
  "x86-unicode",
);
const key = "Software\\ActivityTrackerHookTest";
const value = "Hourprint";
/** The name up to 0.7.0, another program to Windows. */
const oldName = "Activity Tracker";
/** Stands for the app's data folder in `%LOCALAPPDATA%`. */
const bundleId = "com.activitytracker.hooktest";
const installDir = "C:\\hook test";

/**
 * An installer that does what an upgrade does (look, old uninstaller,
 * install), once without the value and once with it, and writes what is there
 * afterwards into `result`, one line each.
 */
const harness = (
  /** @type {string} */ exe,
  /** @type {string} */ result,
  /** @type {string} */ oldDir,
) => `Unicode true
!addplugindir "${plugins}"
!include LogicLib.nsh
!define PRODUCTNAME "${value}"
!define MAINBINARYNAME "activity-tracker"
!define BUNDLEID "${bundleId}"
!define AUTOSTART_KEY "${key}"
!define HOST_ROOT "${key}"
!define WINDOWSUNINSTKEY "${key}\\Uninstall"
!define MANUKEY "${key}\\Maker"
!include "${hooks}"
!insertmacro NSIS_HOOK_PREFINISHPAGE
OutFile "${exe}"
InstallDir "${installDir}"
RequestExecutionLevel user
SilentInstall silent

!macro Upgrade
  Call RememberAutostart
  DeleteRegValue HKCU "\${AUTOSTART_KEY}" "\${PRODUCTNAME}"
  !insertmacro NSIS_HOOK_POSTINSTALL
  ReadRegStr $0 HKCU "\${AUTOSTART_KEY}" "\${PRODUCTNAME}"
  FileWrite $1 "$0$\\n"
!macroend

!macro HostKey browser
  WriteRegStr HKCU "\${HOST_ROOT}\\\${browser}\\NativeMessagingHosts\\\${HOST_NAME}" "" "host.json"
!macroend

Section
  FileOpen $1 "${result}" w
  DeleteRegKey HKCU "\${AUTOSTART_KEY}"
  !insertmacro Upgrade
  WriteRegStr HKCU "\${AUTOSTART_KEY}" "\${PRODUCTNAME}" "old"
  !insertmacro Upgrade
  !insertmacro HostKey "Google\\Chrome"
  !insertmacro HostKey "Microsoft\\Edge"
  !insertmacro HostKey "Chromium"
  !insertmacro NSIS_HOOK_PREUNINSTALL
  ReadRegStr $0 HKCU "\${HOST_ROOT}\\Google\\Chrome\\NativeMessagingHosts\\\${HOST_NAME}" ""
  ReadRegStr $2 HKCU "\${HOST_ROOT}\\Microsoft\\Edge\\NativeMessagingHosts\\\${HOST_NAME}" ""
  ReadRegStr $3 HKCU "\${HOST_ROOT}\\Chromium\\NativeMessagingHosts\\\${HOST_NAME}" ""
  FileWrite $1 "$0$2$3$\\n"

  DeleteRegValue HKCU "${key}" "${value}"
  WriteRegStr HKCU "${key}" "${oldName}" "old"
  WriteRegStr HKCU "${key}\\Uninstall\\${oldName}" "InstallLocation" '"${oldDir}"'
  StrCpy $AutostartBefore ""
  !insertmacro NSIS_HOOK_PREINSTALL
  !insertmacro NSIS_HOOK_POSTINSTALL
  ReadRegStr $0 HKCU "${key}" "${value}"
  ReadRegStr $2 HKCU "${key}" "${oldName}"
  ReadRegStr $3 HKCU "${key}\\Uninstall\\${oldName}" "InstallLocation"
  FileWrite $1 "$0|$2|$3$\\n"
  RmDir /r "$LOCALAPPDATA\\\${BUNDLEID}"
  DeleteRegKey HKCU "\${AUTOSTART_KEY}"
  FileClose $1
SectionEnd
`;

/** The old app's uninstaller, as far as it matters: it deletes the Run value. */
const oldUninstaller = (/** @type {string} */ exe) => `Unicode true
OutFile "${exe}"
RequestExecutionLevel user
SilentInstall silent
Section
  DeleteRegValue HKCU "${key}" "${oldName}"
SectionEnd
`;

/**
 * @param {string} dir
 * @param {string} name
 * @param {string} script
 */
function compile(dir, name, script) {
  const path = join(dir, name);
  writeFileSync(path, script);
  const built = spawnSync(makensis, ["/V2", path], { encoding: "utf8" });
  return built.status === 0
    ? []
    : [`${name} does not compile: ${built.stdout}`];
}

/**
 * A program that runs from the data folder, as the copy of the native host
 * does while a browser is open. It ends on its own after a minute.
 */
function startHost() {
  const dir = join(localData, bundleId, "native-host");
  const exe = join(dir, "native-host-hooktest.exe");
  mkdirSync(dir, { recursive: true });
  copyFileSync(join(process.env.WINDIR ?? "", "System32", "PING.EXE"), exe);
  spawn(exe, ["-n", "60", "127.0.0.1"], { stdio: "ignore" }).unref();
}

/** @returns {string[]} what is wrong, nothing if the hooks work. */
export function problems() {
  if (!existsSync(makensis)) return [`no NSIS to test the hooks: ${makensis}`];
  const dir = mkdtempSync(join(tmpdir(), "tracker-hooks-"));
  try {
    const exe = join(dir, "hooks.exe");
    const result = join(dir, "result.txt");
    const oldDir = join(dir, "old app");
    mkdirSync(oldDir);
    const broken = [
      ...compile(dir, "hooks.nsi", harness(exe, result, oldDir)),
      ...compile(dir, "old.nsi", oldUninstaller(join(oldDir, "uninstall.exe"))),
    ];
    if (broken.length > 0) return broken;
    startHost();
    spawnSync(exe);
    const [off, on, hosts, renamed] = readFileSync(result, "utf8").split("\n");
    const expected = `${installDir}\\activity-tracker.exe --minimized`;
    const found = [];
    if (off !== "") found.push("autostart off: an upgrade turned it on");
    if (on !== expected) {
      found.push(`autostart on: after an upgrade "${String(on)}"`);
    }
    if (hosts !== "") found.push("uninstalling leaves the browsers' keys");
    if (existsSync(join(localData, bundleId))) {
      found.push("uninstalling cannot delete the data: the host still runs");
    }
    if (renamed !== `${expected}||` || existsSync(oldDir)) {
      found.push(`the old app is not replaced: "${String(renamed)}"`);
    }
    return found;
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
