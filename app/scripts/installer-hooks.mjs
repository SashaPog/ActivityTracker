// @ts-check
// Runs the installer hooks (`src-tauri/nsis/hooks.nsh`) in a small installer of
// their own, against a registry key of its own: what an upgrade does to
// "Start with Windows" (task F.1.2). Used by `check-release.mjs`, after a
// build, which is when NSIS is there.
import { spawnSync } from "node:child_process";
import {
  existsSync,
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
const makensis = join(
  process.env.LOCALAPPDATA ?? "",
  "tauri",
  "NSIS-3.13",
  "makensis.exe",
);
const key = "Software\\ActivityTrackerHookTest";
const value = "Activity Tracker";
const installDir = "C:\\hook test";

/**
 * An installer that does what an upgrade does (look, old uninstaller,
 * install), once without the value and once with it, and writes what is there
 * afterwards into `result`, one line each.
 */
const harness = (
  /** @type {string} */ exe,
  /** @type {string} */ result,
) => `Unicode true
!include LogicLib.nsh
!define PRODUCTNAME "${value}"
!define MAINBINARYNAME "activity-tracker"
!define AUTOSTART_KEY "${key}"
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

Section
  FileOpen $1 "${result}" w
  DeleteRegKey HKCU "\${AUTOSTART_KEY}"
  !insertmacro Upgrade
  WriteRegStr HKCU "\${AUTOSTART_KEY}" "\${PRODUCTNAME}" "old"
  !insertmacro Upgrade
  DeleteRegKey HKCU "\${AUTOSTART_KEY}"
  FileClose $1
SectionEnd
`;

/** @returns {string[]} what is wrong, nothing if the hooks work. */
export function problems() {
  if (!existsSync(makensis)) return [`no NSIS to test the hooks: ${makensis}`];
  const dir = mkdtempSync(join(tmpdir(), "tracker-hooks-"));
  try {
    const exe = join(dir, "hooks.exe");
    const result = join(dir, "result.txt");
    writeFileSync(join(dir, "hooks.nsi"), harness(exe, result));
    const built = spawnSync(makensis, ["/V2", join(dir, "hooks.nsi")], {
      encoding: "utf8",
    });
    if (built.status !== 0) return [`hooks do not compile: ${built.stdout}`];
    spawnSync(exe);
    const [off, on] = readFileSync(result, "utf8").split("\n");
    const expected = `${installDir}\\activity-tracker.exe --minimized`;
    const found = [];
    if (off !== "") found.push("autostart off: an upgrade turned it on");
    if (on !== expected) {
      found.push(`autostart on: after an upgrade "${String(on)}"`);
    }
    return found;
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
