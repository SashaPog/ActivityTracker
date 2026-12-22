// @ts-check
// The performance guard (docs/PERF.md, "Guard"):
//   pnpm perf save <label>      builds this commit and keeps its programs
//   pnpm perf run <label>...    measures saved builds in turns, on the same data
//   pnpm perf app <label>...    only the running app, without queries and ticks
//   pnpm perf sources           what each Win32 source costs (R.15.1), of the
//                               last `cargo build --release -p devtools`
// Saved builds and the data are in `target/measure/`. The measured app has its
// own identifier, so it runs next to the dev and the installed app, with its
// own data folder. That folder is deleted afterwards.
import { spawn, spawnSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  rmSync,
} from "node:fs";
import { join, resolve } from "node:path";
import { DatabaseSync } from "node:sqlite";

const root = resolve(import.meta.dirname, "..", "..");
const store = join(root, "target", "measure");
const source = join(store, "source.db");
const CONFIG = "src-tauri/tauri.measure.conf.json";
const TOOLS = [
  "measure-tick",
  "measure-queries",
  "measure-prepare",
  "measure-sources",
];
const APP = "activity-tracker";
const ROUNDS = 3;
const WARM_UP_MS = 15_000;
const MEASURE_MS = 30_000;

/** The four cases: what is open while the app is measured. */
const CASES = [
  { name: "idle in the tray", args: ["--minimized"], overlay: false },
  { name: "overlay", args: ["--minimized"], overlay: true },
  { name: "dashboard", args: [], overlay: false },
  { name: "dashboard and overlay", args: [], overlay: true },
];

const local = process.env.LOCALAPPDATA;
if (!local) throw new Error("LOCALAPPDATA is not set");
const { identifier } = JSON.parse(
  readFileSync(join(root, "app", CONFIG), "utf8"),
);
if (!/\.dev\.measure$/.test(identifier)) throw new Error("unsafe identifier");
const dataDir = join(local, identifier);

/** @param {number} ms */
const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

/**
 * Runs a program to its end and returns what it printed.
 * @param {string} command
 * @param {string[]} args
 */
function run(command, args, options = {}) {
  const r = spawnSync(command, args, { encoding: "utf8", ...options });
  if (r.status !== 0) throw new Error(`${command} failed: ${r.stderr ?? ""}`);
  return r.stdout ?? "";
}

/** Windows lets go of a file a little after its process ended. */
const clearData = () =>
  rmSync(dataDir, {
    recursive: true,
    force: true,
    maxRetries: 20,
    retryDelay: 100,
  });

/** @param {string} label @param {string} name */
const program = (label, name) => join(store, label, `${name}.exe`);

/** @param {string} label */
function save(label) {
  const loud = { stdio: "inherit", shell: true };
  const app = { ...loud, cwd: join(root, "app") };
  run("pnpm", ["tauri", "build", "--no-bundle", "--config", CONFIG], app);
  run("cargo", ["build", "--release", "-p", "devtools"], {
    ...loud,
    cwd: root,
  });
  mkdirSync(join(store, label), { recursive: true });
  for (const name of [APP, ...TOOLS, "native-host"]) {
    // Not under its own name: the measured app must not find and register it.
    const to = name === "native-host" ? "host-for-size" : name;
    copyFileSync(
      join(root, "target", "release", `${name}.exe`),
      program(label, to),
    );
  }
  console.log(`Saved as ${label}`);
}

/**
 * CPU time and private working set of a process and everything below it;
 * `ownMs` is the CPU time of the process alone.
 * @param {number} pid
 * @returns {{cpuMs: number, ownMs: number, mb: number, processes: number}}
 */
function usage(pid) {
  const script = `
    $all = Get-CimInstance Win32_Process
    $tree = @(${pid}); $new = $tree
    while ($new) { $new = @($all | ? { $new -contains $_.ParentProcessId } | % { $_.ProcessId }); $tree += $new }
    $ws = @{}; Get-CimInstance Win32_PerfRawData_PerfProc_Process | % { $ws[[int]$_.IDProcess] = $_.WorkingSetPrivate }
    $mine = $all | ? { $tree -contains $_.ProcessId }
    $cpu = 0; $mem = 0; $own = 0
    $mine | % { $t = ($_.KernelModeTime + $_.UserModeTime) / 10000; $cpu += $t; if ($_.ProcessId -eq ${pid}) { $own = $t }; $mem += $ws[[int]$_.ProcessId] }
    @{ cpuMs = $cpu; ownMs = $own; mb = $mem / 1MB; processes = @($mine).Count } | ConvertTo-Json -Compress`;
  return JSON.parse(run("powershell.exe", ["-NoProfile", "-Command", script]));
}

/**
 * Starts the app for one case and measures it.
 * @param {string} label
 * @param {typeof CASES[number]} kase
 */
async function measureApp(label, kase) {
  clearData();
  mkdirSync(dataDir, { recursive: true });
  const mode = kase.overlay ? "overlay" : "plain";
  run(program(label, "measure-prepare"), [source, dataDir, mode]);
  const app = spawn(program(label, APP), kase.args, { stdio: "ignore" });
  const pid = app.pid;
  if (!pid) throw new Error("the app did not start");
  const ended = new Promise((done) => app.once("exit", done));
  try {
    await sleep(WARM_UP_MS);
    const before = usage(pid);
    const start = performance.now();
    await sleep(MEASURE_MS);
    const after = usage(pid);
    if (app.exitCode !== null) throw new Error("the app ended by itself");
    const percent = 100 / (performance.now() - start);
    return {
      cpu: (after.cpuMs - before.cpuMs) * percent,
      own: (after.ownMs - before.ownMs) * percent,
      mb: after.mb,
      processes: after.processes,
    };
  } finally {
    spawnSync("taskkill", ["/PID", String(pid), "/T", "/F"]);
    await ended;
  }
}

/** @param {number[]} values */
const median = (values) =>
  values.toSorted((a, b) => a - b)[Math.floor(values.length / 2)] ?? NaN;

/** @param {string[]} labels */
async function measureApps(labels) {
  console.log("\nApp and its WebView2 processes (CPU: % of one core)");
  for (const kase of CASES) {
    /** @type {Map<string, {cpu: number, own: number, mb: number, processes: number}[]>} */
    const results = new Map(labels.map((l) => [l, []]));
    for (let round = 0; round < ROUNDS; round++) {
      for (const label of labels) {
        results.get(label)?.push(await measureApp(label, kase));
      }
    }
    for (const [label, r] of results) {
      const cpu = r.map((x) => x.cpu);
      const own = r.map((x) => x.own);
      const all = own.map((x) => x.toFixed(2)).join(", ");
      const mb = median(r.map((x) => x.mb)).toFixed(1);
      console.log(
        `  ${kase.name} | ${label} | ${r[0]?.processes} processes | ${mb} MB | CPU ${median(cpu).toFixed(2)} %, app process alone ${median(own).toFixed(2)} % (${all})`,
      );
    }
  }
  clearData();
}

/** Keeps one copy of the dev database, so that all runs use the same data. */
function copyDevData() {
  const dev = join(dataDir, "..", identifier.replace(/\.measure$/, ""));
  const db = new DatabaseSync(join(dev, "tracker.db"), { readOnly: true });
  db.prepare("VACUUM INTO ?").run(source);
  db.close();
}

/**
 * @param {string[]} labels
 * @param {string[]} tools measured before the app
 */
async function measure(labels, tools) {
  for (const label of labels) {
    if (!existsSync(program(label, APP))) throw new Error(`no build ${label}`);
  }
  if (!existsSync(source)) copyDevData();
  for (const name of tools) {
    for (const label of labels) {
      console.log(`\n${name} | ${label}`);
      const args = name === "measure-queries" ? ["--db", source] : [];
      console.log(run(program(label, name), args).trimEnd());
    }
  }
  await measureApps(labels);
}

/** Sets of sources that a process samples once a second (`pnpm perf sources`). */
const CORE = ["window", "input"];
const SOURCE_SETS = [
  { name: "nothing (the process alone)", on: [] },
  { name: "window and input", on: CORE },
  { name: "+ fullscreen", on: [...CORE, "fullscreen"] },
  { name: "+ gamepad", on: [...CORE, "gamepad"] },
  { name: "+ sound", on: [...CORE, "sound"] },
  { name: "+ microphone", on: [...CORE, "microphone"] },
  { name: "+ background", on: [...CORE, "background"] },
  {
    name: "all",
    on: [...CORE, "fullscreen", "gamepad", "sound", "microphone", "background"],
  },
];

/**
 * One process that samples only `on`, for `WARM_UP_MS` + `MEASURE_MS`.
 * @param {string} tool
 * @param {string[]} on
 */
async function measureSources(tool, on) {
  const seconds = (WARM_UP_MS + MEASURE_MS) / 1000 + 5;
  const child = spawn(tool, ["hold", String(seconds), ...on], {
    stdio: "ignore",
  });
  const pid = child.pid;
  if (!pid) throw new Error("the process did not start");
  try {
    await sleep(WARM_UP_MS);
    const before = usage(pid);
    await sleep(MEASURE_MS);
    const after = usage(pid);
    return {
      cpu: ((after.ownMs - before.ownMs) * 100) / MEASURE_MS,
      mb: after.mb,
    };
  } finally {
    spawnSync("taskkill", ["/PID", String(pid), "/F"]);
  }
}

async function measureAllSources() {
  const tool = join(root, "target", "release", "measure-sources.exe");
  if (!existsSync(tool))
    throw new Error("build it: cargo build --release -p devtools");
  console.log("\nOne tick of each source alone (mean and longest, µs)");
  console.log(run(tool, ["time"]).trimEnd());
  console.log(
    "\nA process that samples these once a second (CPU: % of one core)",
  );
  for (const set of SOURCE_SETS) {
    const runs = [];
    for (let round = 0; round < ROUNDS; round++) {
      runs.push(await measureSources(tool, set.on));
    }
    const cpu = runs.map((r) => r.cpu.toFixed(2)).join(", ");
    const mb = median(runs.map((r) => r.mb)).toFixed(1);
    console.log(
      `  ${set.name} | ${mb} MB | CPU ${median(runs.map((r) => r.cpu)).toFixed(2)} % (${cpu})`,
    );
  }
}

const [command, ...labels] = process.argv.slice(2);
if (command === "save" && /^[\w.-]+$/.test(labels[0] ?? "")) {
  save(labels[0] ?? "");
} else if (command === "run" && labels.length > 0) {
  await measure(labels, ["measure-tick", "measure-queries"]);
} else if (command === "app" && labels.length > 0) {
  await measure(labels, []);
} else if (command === "sources") {
  await measureAllSources();
} else {
  console.error(
    "Usage: pnpm perf save <label> | pnpm perf run|app <label>... | pnpm perf sources",
  );
  process.exitCode = 1;
}
