import { last } from "../data/list";
import type {
  Commands,
  Count,
  Run,
  TimelinePiece,
} from "../../src/api/generated";
import type { Playing } from "../data/world";
import { daysIn, resolve, weekday } from "../data/time";
import type { State } from "./state";
import { cut, grouped, totals, used, type Cut } from "./sum";
import { pageName } from "./stats";
import { sortedInto, whoIs } from "./who";

type Args<K extends keyof Commands> = Commands[K]["args"];

const NOBODY = {
  kind: "nobody" as const,
  name: "",
  value: "",
  title: null,
  url: null,
  category: null,
  level: null,
};

function mainPiece(state: State, c: Cut): TimelinePiece {
  const at = {
    start_ms: c.start,
    end_ms: c.end,
    layer: "main" as const,
    state: c.segment.state,
  };
  const { app, site, page } = c.segment;
  if (!c.who || !app) return { ...at, ...NOBODY };
  const sorted = sortedInto(state, { app, site, page });
  const named = c.who.kind === "app" || c.who.kind === "site";
  return {
    ...at,
    kind: c.who.kind,
    name: c.who.name ?? "Private time",
    value: c.who.value,
    title: named ? pageName(c) : null,
    url: named ? (page?.url ?? null) : null,
    category: sorted.category,
    level: sorted.level,
  };
}

function playingPiece(state: State, p: Playing): TimelinePiece {
  const sorted = sortedInto(state, p);
  const who = whoIs(state, p);
  return {
    start_ms: p.start,
    end_ms: p.end,
    layer: p.watched ? "bg_watch" : "bg_audio",
    state: "active",
    kind: who.kind,
    name: who.name ?? "Private time",
    value: who.value,
    title: p.page?.title ?? "Evening mix",
    url: p.page?.url ?? null,
    category: sorted.category,
    level: sorted.level,
  };
}

function playingIn(state: State, from: number, to: number) {
  return state.world.playing.filter((p) => p.end > from && p.start < to);
}

function timeline(state: State, a: Args<"stats_timeline">) {
  const range = resolve(a.range);
  const main = cut(state, range).map((c) => mainPiece(state, c));
  const behind = playingIn(state, range.from_ms, range.to_ms).map((p) =>
    playingPiece(state, p),
  );
  return { range, pieces: [...main, ...behind] };
}

function colorOf(state: State, c: Cut) {
  const { app, site, page } = c.segment;
  if (!app) return null;
  const { category } = sortedInto(state, { app, site, page });
  return state.categories.find((x) => x.id === category) ?? null;
}

const SESSION_GAP = 3 * 60_000;

/** Runs of cuts of one name with no real break between them. */
function runs(cuts: Cut[], nameOf: (c: Cut) => string | null) {
  const out: { name: string; cuts: Cut[] }[] = [];
  for (const c of cuts) {
    const name = nameOf(c);
    if (name === null) continue;
    const prev = last(out);
    const gap = c.start - (last(prev?.cuts ?? [])?.end ?? 0);
    if (prev?.name === name && gap < SESSION_GAP) prev.cuts.push(c);
    else out.push({ name, cuts: [c] });
  }
  return out;
}

const spanOf = (name: string, cuts: Cut[]) => ({
  name,
  start_ms: cuts[0]?.start ?? 0,
  end_ms: last(cuts)?.end ?? 0,
});

export function focusSessions(state: State, cuts: Cut[]): Run[] {
  const long = runs(cuts, (c) => colorOf(state, c)?.name ?? null);
  return long
    .map((r) => ({
      ...spanOf(r.name, r.cuts),
      color: colorOf(state, r.cuts[0])?.color ?? null,
    }))
    .filter((r) => r.end_ms - r.start_ms >= 15 * 60_000);
}

function focus(state: State, a: Args<"stats_focus">) {
  const range = resolve(a.range);
  const sessions = focusSessions(state, cut(state, range));
  const lengths = sessions.map((s) => s.end_ms - s.start_ms);
  const sum = lengths.reduce((x, y) => x + y, 0);
  return {
    sessions,
    average_ms: sessions.length ? sum / sessions.length : 0,
    longest_ms: Math.max(0, ...lengths),
    days: daysIn(range).map((day) => ({
      label: day,
      count: sessions.filter(
        (s) =>
          s.start_ms >= resolve({ kind: "day", day }).from_ms &&
          s.start_ms < resolve({ kind: "day", day }).to_ms,
      ).length,
    })),
  };
}

export function switchesIn(cuts: Cut[]): number {
  const names = cuts.map((c) => c.who?.id).filter((x) => x !== undefined);
  return names.filter((n, i) => i > 0 && n !== names[i - 1]).length;
}

function switches(state: State, a: Args<"stats_switches">) {
  const range = resolve(a.range);
  const cuts = cut(state, range);
  const total = switchesIn(cuts);
  const hours = used(cuts) / 3_600_000;
  const by: Count[] =
    a.range.kind === "day"
      ? [...grouped(cuts, (c) => new Date(c.start).getHours())].map(
          ([hour, group]) => ({
            label: `${String(hour).padStart(2, "0")}:00`,
            count: switchesIn(group),
          }),
        )
      : daysIn(range).map((day) => ({
          label: day,
          count: switchesIn(cut(state, resolve({ kind: "day", day }))),
        }));
  return { total, per_hour: Math.round(total / Math.max(hours, 1)), by };
}

/** Average used time: Monday first, then by hour of the clock. */
export function heat(state: State, from: number, to: number) {
  const cuts = cut(state, { from_ms: from, to_ms: to });
  const sums = Array.from({ length: 7 }, () => Array<number>(24).fill(0));
  const seen = Array.from({ length: 7 }, () => new Set<string>());
  for (const c of cuts) {
    if (used([c]) === 0) continue;
    const day = daysIn({ from_ms: c.start, to_ms: c.start + 1 })[0] ?? "";
    const row = weekday(day);
    seen[row]?.add(day);
    const hours = sums[row];
    const hour = new Date(c.start).getHours();
    hours[hour] = (hours[hour] ?? 0) + c.end - c.start;
  }
  return {
    days: sums.map((row, i) =>
      row.map((ms) => Math.min(3_600_000, ms / (seen[i]?.size || 1))),
    ),
    count: seen.reduce((n, s) => n + s.size, 0),
  };
}

function heatmap(state: State, a: Args<"stats_heatmap">) {
  const range = resolve(a.range);
  const found = heat(state, range.from_ms, range.to_ms);
  return {
    days: found.days,
    day_start_hour: 4,
    days_with_data: found.count,
  };
}

export function gameRuns(cuts: Cut[]) {
  return runs(cuts, (c) => (c.who?.block === "games" ? c.who.name : null)).map(
    (r) => ({ run: spanOf(r.name, r.cuts), time: totals(r.cuts) }),
  );
}

function gameSessions(state: State, a: Args<"stats_game_sessions">) {
  const range = resolve(a.range);
  return {
    sessions: gameRuns(cut(state, range)).map(({ run, time }) => ({
      run: { ...run, color: "#f5c518" },
      active_ms: time.active_ms,
      passive_ms: time.passive_ms,
      afk_ms: time.afk_ms,
    })),
  };
}

function playedRow(state: State, p: Playing) {
  const piece = playingPiece(state, p);
  return {
    watching: p.watched,
    name: piece.name,
    title: piece.title,
    ms: p.end - p.start,
    start_ms: p.start,
    end_ms: p.end,
    days: 0,
    playing: p.end >= state.now - 60_000,
  };
}

function played(state: State, a: Args<"stats_played">) {
  const range = resolve(a.range);
  const rows = playingIn(state, range.from_ms, range.to_ms).map((p) =>
    playedRow(state, p),
  );
  if (a.range.kind === "day") return { stretches: rows, sources: [] };
  const bySource = new Map<string, (typeof rows)[number][]>();
  for (const row of rows) {
    const key = `${String(row.watching)} ${row.name} ${row.title ?? ""}`;
    bySource.set(key, [...(bySource.get(key) ?? []), row]);
  }
  const sources = [...bySource.values()].map((group) => ({
    ...group[0],
    ms: group.reduce((ms, r) => ms + r.ms, 0),
    days: new Set(group.map((r) => new Date(r.start_ms).toDateString())).size,
    start_ms: 0,
    end_ms: 0,
  }));
  return { stretches: [], sources: sources.sort((x, y) => y.ms - x.ms) };
}

export const pageCommands = {
  stats_timeline: timeline,
  stats_focus: focus,
  stats_switches: switches,
  stats_heatmap: heatmap,
  stats_game_sessions: gameSessions,
  stats_played: played,
};
