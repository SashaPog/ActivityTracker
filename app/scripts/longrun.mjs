// @ts-check
// Long runs of the installed app (task T.1.4, docs/TESTING.md):
//   pnpm longrun watch                samples its memory and CPU every minute,
//                                     until Ctrl+C, into target/longrun/
//   pnpm longrun check <db> <log> <since>
//                                     rows, log and samples since that time
// `check` reads copies only; give it a copy of the database, never prod's.
import { spawnSync } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { DatabaseSync } from "node:sqlite";
import {
  checkRows,
  cpuSpent,
  logProblems,
  summarize,
} from "./longrun-report.mjs";
import { usage } from "./process-usage.mjs";

const dir = resolve(import.meta.dirname, "..", "..", "target", "longrun");
const samples = join(dir, "usage.csv");
const EVERY_MS = 60_000;

/** The installed app's process; dev and test builds live elsewhere. */
function appPid() {
  const script = `(Get-Process activity-tracker -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq "$env:LOCALAPPDATA\\Activity Tracker\\activity-tracker.exe" }).Id`;
  const r = spawnSync("powershell.exe", ["-NoProfile", "-Command", script], {
    encoding: "utf8",
  });
  const pid = Number(r.stdout.trim());
  if (!pid) throw new Error("the installed app is not running");
  return pid;
}

async function watch() {
  mkdirSync(dir, { recursive: true });
  const pid = appPid();
  let last = { ...usage(pid), at: Date.now() };
  console.log(`Sampling process ${pid} into ${samples}. Ctrl+C ends it.`);
  for (;;) {
    await new Promise((done) => setTimeout(done, EVERY_MS));
    const now = { ...usage(pid), at: Date.now() };
    const percent = 100 / (now.at - last.at);
    const cpu = cpuSpent(last.byPid, now.byPid) * percent;
    const own = (now.ownMs - last.ownMs) * percent;
    const line = [
      new Date(now.at).toISOString(),
      now.mb.toFixed(1),
      cpu.toFixed(2),
      own.toFixed(2),
      now.processes,
    ];
    appendFileSync(samples, `${line.join(",")}\n`);
    last = now;
  }
}

/** @param {number} since */
function readSamples(since) {
  if (!existsSync(samples)) return [];
  return readFileSync(samples, "utf8")
    .trim()
    .split("\n")
    .map((l) => l.split(","))
    .filter(([time = ""]) => Date.parse(time) >= since)
    .map(([, mb, cpu, own, processes]) => ({
      mb: Number(mb),
      cpu: Number(cpu),
      own: Number(own),
      processes: Number(processes),
    }));
}

/** @param {string} db @param {string} log @param {string} since */
function check(db, log, since) {
  const from = Date.parse(since);
  if (Number.isNaN(from)) throw new Error(`not a time: ${since}`);
  const conn = new DatabaseSync(db, { readOnly: true });
  const rows = conn
    .prepare(
      "SELECT layer, state, start_ms, end_ms FROM segments WHERE end_ms >= ?",
    )
    .all(from);
  conn.close();
  const result = checkRows(
    /** @type {import("./longrun-report.mjs").Row[]} */ (
      /** @type {unknown} */ (rows)
    ),
  );
  console.log(JSON.stringify(result, null, 2));
  console.log(logProblems(readFileSync(log, "utf8"), since).join("\n"));
  console.table(summarize(readSamples(from)));
}

const [command, ...args] = process.argv.slice(2);
const [db, log, since] = args;
if (command === "watch") await watch();
else if (command === "check" && db && log && since) check(db, log, since);
else throw new Error("usage: pnpm longrun watch | check <db> <log> <since>");
