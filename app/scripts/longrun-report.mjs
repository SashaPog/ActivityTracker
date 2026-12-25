// @ts-check
// What a long run left behind (task T.1.4): rows, log and memory samples.

/** A hole between two `main` rows longer than this is listed. */
const HOLE_MS = 60_000;

/**
 * @typedef {{layer: string, state: string, start_ms: number, end_ms: number}} Row
 * @typedef {{mb: number, cpu: number, own: number, processes: number}} Sample
 */

/** @param {Row[]} rows of one layer, by start */
function overlaps(rows) {
  let end = -Infinity;
  return rows.filter((r) => {
    const bad = r.start_ms < end && r.end_ms > r.start_ms;
    end = Math.max(end, r.end_ms);
    return bad;
  });
}

/** @param {Row[]} rows of one layer, by start */
function holes(rows) {
  return rows.slice(1).flatMap((r, i) => {
    const from = rows[i]?.end_ms ?? r.start_ms;
    return r.start_ms - from > HOLE_MS ? [{ from, to: r.start_ms }] : [];
  });
}

/**
 * @param {Row[]} rows every layer, in any order
 */
export function checkRows(rows) {
  const sorted = rows.toSorted((a, b) => a.start_ms - b.start_ms);
  const layers = Map.groupBy(sorted, (r) => r.layer);
  /** @type {Record<string, number>} */
  const stateMs = {};
  for (const r of layers.get("main") ?? []) {
    stateMs[r.state] = (stateMs[r.state] ?? 0) + r.end_ms - r.start_ms;
  }
  return {
    rows: rows.length,
    overlaps: [...layers.values()].flatMap(overlaps),
    holes: holes(layers.get("main") ?? []),
    stateMs,
  };
}

/**
 * CPU time a process tree spent between two samples, by process: one that
 * ended takes nothing back, one that started counts from its start.
 * @param {Record<string, number>} before
 * @param {Record<string, number>} after
 */
export function cpuSpent(before, after) {
  return Object.entries(after).reduce(
    (sum, [pid, ms]) => sum + Math.max(0, ms - (before[pid] ?? 0)),
    0,
  );
}

/** The warnings and errors of a log, from `since` (ISO time) on. */
export function logProblems(
  /** @type {string} */ text,
  /** @type {string} */ since,
) {
  const from = Date.parse(since);
  return text.split(/\r?\n/).filter((line) => {
    const [time = "", level = ""] = line.split(/\s+/);
    return (level === "WARN" || level === "ERROR") && Date.parse(time) >= from;
  });
}

/** @param {number[]} values */
const median = (values) =>
  values.toSorted((a, b) => a - b)[Math.floor(values.length / 2)] ?? NaN;

/** Median and most, with windows closed (one process) and open. */
export function summarize(/** @type {Sample[]} */ samples) {
  const groups = Map.groupBy(samples, (s) =>
    s.processes === 1 ? "tray only" : "with windows",
  );
  return [...groups].map(([name, s]) => ({
    name,
    minutes: s.length,
    mbMedian: median(s.map((x) => x.mb)),
    mbMax: Math.max(...s.map((x) => x.mb)),
    cpuMedian: median(s.map((x) => x.cpu)),
    ownCpuMedian: median(s.map((x) => x.own)),
  }));
}
