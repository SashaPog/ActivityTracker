import type { NowLabel, StripState } from "./api/generated";

/** What each state is called, everywhere in the UI. */
export const STATE_LABELS: Record<StripState, string> = {
  active: "Active",
  passive: "Passive",
  afk: "AFK",
  away: "Away",
  desktop: "Desktop",
  pending: "Pending",
};

/** No-break space: keeps a number and its unit on one line (task 3.10.1). */
const NBSP = "\u00a0";

/**
 * "3 h 20 min", "12 min", "45 s" (SPEC §9.1); with `seconds` (live timers
 * on Today, task 3.5.4) "3 h 20 min 5 s", "54 min 12 s". Rounds down.
 * Negative input counts as 0. Each "<number> <unit>" pair is joined by a
 * no-break space, so a line can only break between pairs.
 */
export function formatDuration(
  ms: number,
  opts: { seconds?: boolean } = {},
): string {
  const totalS = Math.max(0, Math.floor(ms / 1000));
  if (totalS < 60) return `${totalS}${NBSP}s`;
  const h = Math.floor(totalS / 3600);
  const min = Math.floor((totalS % 3600) / 60);
  const hm = h > 0 ? `${h}${NBSP}h ${min}${NBSP}min` : `${min}${NBSP}min`;
  return opts.seconds ? `${hm} ${totalS % 60}${NBSP}s` : hm;
}

/**
 * `parts` (ms) rounded down to whole `unitMs` so that they add up to their
 * sum rounded down to whole units (largest remainder). Shown next to that
 * sum, the rounded parts always add up to it. Negative parts count as 0.
 */
export function splitUnits(parts: readonly number[], unitMs: number): number[] {
  const clamped = parts.map((p) => Math.max(0, p));
  const total = Math.floor(clamped.reduce((a, b) => a + b, 0) / unitMs);
  const exact = clamped.map((p) => p / unitMs);
  const units = exact.map(Math.floor);
  let left = total - units.reduce((a, b) => a + b, 0);
  const order = exact
    .map((e, i) => ({ i, rem: e - Math.floor(e) }))
    .sort((a, b) => b.rem - a.rem || a.i - b.i);
  for (const { i } of order) {
    if (left <= 0) break;
    units[i] = (units[i] ?? 0) + 1;
    left--;
  }
  return units.map((u) => u * unitMs);
}

/**
 * Each part's share of their sum in whole percent, rounded so the shares add
 * up to exactly 100 (largest remainder). All zeros give all zeros.
 */
export function percentShares(parts: readonly number[]): number[] {
  const clamped = parts.map((p) => Math.max(0, p));
  const total = clamped.reduce((a, b) => a + b, 0);
  if (total === 0) return clamped.map(() => 0);
  const exact = clamped.map((p) => (p * 100) / total);
  const shares = exact.map(Math.floor);
  let left = 100 - shares.reduce((a, b) => a + b, 0);
  const order = exact
    .map((e, i) => ({ i, rem: e - Math.floor(e) }))
    .sort((a, b) => b.rem - a.rem || a.i - b.i);
  for (const { i } of order) {
    if (left === 0) break;
    shares[i] = (shares[i] ?? 0) + 1;
    left--;
  }
  return shares;
}

/**
 * The hint shown next to a day when days do not start at midnight
 * (SPEC §5.2): "Day starts at 04:00". `null` for midnight.
 */
export function dayStartHint(hour: number): string | null {
  if (hour === 0) return null;
  return `Day starts at ${String(hour).padStart(2, "0")}:00`;
}

const AWAY_LABELS = {
  lock: "Locked",
  sleep: "Asleep",
  shutdown: "Shut down",
  disconnect: "Disconnected",
  unknown: "Away",
} as const;

/**
 * What is in front, as shown (privacy-filtered by Rust): the app or alias
 * name, "Private time", "Desktop" or the away reason.
 */
export function nowLabelText(l: NowLabel): string {
  switch (l.type) {
    case "app":
    case "alias":
      return l.name;
    case "private":
      return "Private time";
    case "desktop":
      return "Desktop";
    case "away":
      return AWAY_LABELS[l.reason];
  }
}

/** "163.8 MB", "512 KB", "0 B" (SI units, one decimal from MB up). */
export function formatBytes(n: number): string {
  const b = Math.max(0, n);
  if (b < 1000) return `${String(b)}${NBSP}B`;
  if (b < 1_000_000) return `${String(Math.round(b / 1000))}${NBSP}KB`;
  if (b < 1_000_000_000) return `${(b / 1_000_000).toFixed(1)}${NBSP}MB`;
  return `${(b / 1_000_000_000).toFixed(1)}${NBSP}GB`;
}
