// @ts-check
// Memory and CPU time of a running program, for the measuring scripts.
import { spawnSync } from "node:child_process";

/**
 * CPU time and private working set of a process and everything below it;
 * `ownMs` is the CPU time of the process alone, `byPid` that of each one.
 * @param {number} pid
 * @returns {{cpuMs: number, ownMs: number, mb: number, processes: number, byPid: Record<string, number>}}
 */
export function usage(pid) {
  const script = `
    $all = Get-CimInstance Win32_Process
    $tree = @(${pid}); $new = $tree
    while ($new) { $new = @($all | ? { $new -contains $_.ParentProcessId } | % { $_.ProcessId }); $tree += $new }
    $ws = @{}; Get-CimInstance Win32_PerfRawData_PerfProc_Process | % { $ws[[int]$_.IDProcess] = $_.WorkingSetPrivate }
    $mine = $all | ? { $tree -contains $_.ProcessId }
    $cpu = 0; $mem = 0; $own = 0; $by = @{}
    $mine | % { $t = ($_.KernelModeTime + $_.UserModeTime) / 10000; $cpu += $t; $by["$($_.ProcessId)"] = $t; if ($_.ProcessId -eq ${pid}) { $own = $t }; $mem += $ws[[int]$_.ProcessId] }
    @{ cpuMs = $cpu; ownMs = $own; mb = $mem / 1MB; processes = @($mine).Count; byPid = $by } | ConvertTo-Json -Compress`;
  const r = spawnSync("powershell.exe", ["-NoProfile", "-Command", script], {
    encoding: "utf8",
  });
  if (r.status !== 0) throw new Error(`process query failed: ${r.stderr}`);
  return JSON.parse(r.stdout);
}
