// @ts-check
// `pnpm days:compare <old> <new>`: two traces of the recorded days
// (crates/tracker-engine/src/collector/tests/recorded.rs), folders in
// `target/`. Fails if anything but a live snapshot differs: a case, a total, a
// stored row, a name or a step. Reports which snapshots differ, and how.
import { readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";

const target = resolve(import.meta.dirname, "..", "..", "target");
const LIVE = "  live ";

/**
 * @typedef {{ cases: string[], stored: string[], rows: string[], live: string[] }} Day
 * @typedef {{ times: string, pieces: string[], rest: string }} Snapshot
 */

/**
 * `stored` is every line that is no snapshot, without the last fingerprint,
 * which is the one of the snapshots.
 * @param {string} path
 * @returns {Day}
 */
function readDay(path) {
  const lines = readFileSync(path, "utf8").split("\n");
  const totals = lines.findIndex((l) => /^ *\d+ rows /.test(l));
  const rows = lines.slice(lines.indexOf("rows") + 1, lines.indexOf("names"));
  if (totals < 0 || rows.length === 0) throw new Error(`no whole day: ${path}`);
  const stored = lines.map((l, i) =>
    i === totals ? l.replace(/ \w+$/, "") : l,
  );
  return {
    cases: lines.slice(1, totals),
    stored: stored.filter((l) => !l.startsWith(LIVE)),
    rows,
    live: lines.filter((l) => l.startsWith(LIVE)),
  };
}

/** @param {string} line @returns {Snapshot} */
function parse(line) {
  const pieces = [...line.matchAll(/ \[(-?\d+\.\.-?\d+\??) [^\]]*\]/g)].map(
    (m) => m[0],
  );
  const rest = pieces.reduce((text, p) => text.replace(p, ""), line);
  const times = /live \S+/.exec(rest)?.[0] ?? "";
  return { times, pieces, rest: rest.replace(times, "") };
}

/** @param {string[]} from @param {string[]} without */
function minus(from, without) {
  const left = [...without];
  return from.filter((p) => {
    const i = left.indexOf(p);
    if (i >= 0) left.splice(i, 1);
    return i < 0;
  });
}

/** @param {string} piece */
function lengthMs(piece) {
  const [start = 0, end = 0] = (piece.match(/-?\d+/g) ?? []).map(Number);
  return end - start;
}

/** How a snapshot changed. @param {string} was @param {string} now */
function kindOf(was, now) {
  const [a, b] = [parse(was), parse(now)];
  const kinds = [
    a.times !== b.times && "other settled or current time",
    a.rest !== b.rest && "other focus, session, pending or background time",
    minus(a.pieces, b.pieces).length > 0 && "pieces removed",
    minus(b.pieces, a.pieces).length > 0 && "pieces added",
  ];
  return kinds.filter((k) => k !== false).join(" + ");
}

/** @param {string} was @param {string} now */
function shownLessMs(was, now) {
  /** @param {string} line */
  const total = (line) =>
    parse(line).pieces.reduce((ms, p) => ms + lengthMs(p), 0);
  return total(was) - total(now);
}

/** @param {Map<string, number>} counts @param {string} key */
const count = (counts, key) => counts.set(key, (counts.get(key) ?? 0) + 1);

const [oldName, newName] = process.argv.slice(2);
if (!oldName || !newName)
  throw new Error("usage: pnpm days:compare <old> <new>");
const files = readdirSync(join(target, oldName));
const newFiles = readdirSync(join(target, newName));
if (files.length === 0 || files.join() !== newFiles.join())
  throw new Error("not the same days");

/** @type {string[]} */
const broken = [];
/** @type {Map<string, number>} */
const kinds = new Map();
/** Days with each case: all of them, and the changed ones. @type {Map<string, number>} */
const allCases = new Map();
/** @type {Map<string, number>} */
const cases = new Map();
/** @type {{ day: string, was: string, now: string, ms: number }[]} */
const changed = [];
let rows = 0;
let snapshots = 0;

for (const file of files) {
  const [a, b] = [
    readDay(join(target, oldName, file)),
    readDay(join(target, newName, file)),
  ];
  rows += a.rows.length;
  snapshots += a.live.length;
  a.cases.forEach((c) => count(allCases, c));
  if (
    a.stored.join("\n") !== b.stored.join("\n") ||
    a.live.length !== b.live.length
  ) {
    broken.push(file);
    continue;
  }
  const before = changed.length;
  a.live.forEach((was, i) => {
    const now = b.live[i] ?? "";
    if (was === now) return;
    count(kinds, kindOf(was, now));
    changed.push({ day: file, was, now, ms: shownLessMs(was, now) });
  });
  if (changed.length > before) a.cases.forEach((c) => count(cases, c));
}

const days = new Set(changed.map((c) => c.day)).size;
console.log(
  `${files.length} days, ${rows} stored rows, ${snapshots} live snapshots compared`,
);
console.log(
  `Days with another case, total, row, name or step: ${broken.length}`,
);
console.log(
  `Days where only live snapshots differ: ${days} (${changed.length} snapshots)`,
);
for (const [kind, n] of kinds) console.log(`  ${n} ${kind}`);
const ms = changed.map((c) => c.ms);
if (ms.length > 0) {
  const sum = ms.reduce((a, b) => a + b, 0);
  const [least, most] = [
    ms.reduce((a, b) => Math.min(a, b)),
    ms.reduce((a, b) => Math.max(a, b)),
  ];
  console.log(
    `Shown less per changed snapshot: ${least} to ${most} ms, ${Math.round(sum / ms.length)} on average`,
  );
}
/** @param {string} c */
const share = (c) => (cases.get(c) ?? 0) / (allCases.get(c) ?? 1);
console.log("Changed days per case, highest share first:");
for (const c of [...cases.keys()]
  .sort((a, b) => share(b) - share(a))
  .slice(0, 10)) {
  console.log(
    `  ${Math.round(share(c) * 100)} % (${cases.get(c)} of ${allCases.get(c)}) ${c}`,
  );
}
const shortest = [...changed].sort((a, b) => a.was.length - b.was.length);
const other = shortest.find((c) => c.day !== shortest[0]?.day);
for (const c of [shortest[0], other]) {
  if (c) console.log(`Example, day ${c.day}:\n  was${c.was}\n  now${c.now}`);
}
if (broken.length > 0) {
  console.error(`NOT only live snapshots: ${broken.slice(0, 10).join(", ")}`);
  process.exitCode = 1;
}
