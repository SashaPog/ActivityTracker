import { last } from "../data/list";
import type {
  Block,
  Commands,
  DayStrip,
  Detail,
  DetailQuery,
  StripBar,
  TimeRange,
  TopQuery,
} from "../../src/api/generated";
import { addDays, dayOf, dayStart, daysIn, resolve } from "../data/time";
import type { State } from "./state";
import { add, byUsed, cut, grouped, noTimes, totals, used } from "./sum";
import type { Cut } from "./sum";

type Args<K extends keyof Commands> = Commands[K]["args"];

function spent(cuts: Cut[], state: string) {
  return cuts
    .filter((c) => c.segment.state === state)
    .reduce((ms, c) => ms + c.end - c.start, 0);
}

function summary(state: State, a: Args<"stats_summary">) {
  const range = resolve(a.range);
  const cuts = cut(state, range, a.untilMs);
  return {
    range,
    ...totals(cuts),
    away_ms: spent(cuts, "away"),
    desktop_ms: spent(cuts, "desktop"),
  };
}

function background(state: State, a: Args<"stats_background">) {
  const range = resolve(a.range);
  const to = Math.min(range.to_ms, a.untilMs ?? range.to_ms);
  const sum = { range, watch_ms: 0, audio_ms: 0 };
  for (const p of state.world.playing) {
    const ms = Math.min(p.end, to) - Math.max(p.start, range.from_ms);
    if (ms <= 0) continue;
    sum[p.watched ? "watch_ms" : "audio_ms"] += ms;
  }
  return sum;
}

const blockCuts = (cuts: Cut[], block: Block) =>
  cuts.filter((c) => c.who?.block === block);

function blocks(state: State, a: Args<"stats_blocks">) {
  const range = resolve(a.range);
  const cuts = cut(state, range, a.untilMs);
  return {
    range,
    browser: totals(blockCuts(cuts, "browser")),
    games: totals(blockCuts(cuts, "games")),
    apps: totals(blockCuts(cuts, "apps")),
  };
}

function topEntries(cuts: Cut[]) {
  return [...grouped(cuts, (c) => c.who?.id ?? null).values()]
    .map((group) => {
      const who = group[0]?.who as NonNullable<Cut["who"]>;
      return {
        id: who.id,
        key: who.key,
        name: who.name,
        exe_name: who.exe,
        ...totals(group),
      };
    })
    .filter((e) => e.used_ms > 0)
    .sort(byUsed);
}

function top(state: State, a: { query: TopQuery }) {
  const range = resolve(a.query.range);
  const cuts = cut(state, range, a.query.until_ms);
  const all = topEntries(blockCuts(cuts, a.query.block));
  return { range, entries: all.slice(0, a.query.limit), total: all.length };
}

function detail(state: State, { query }: { query: DetailQuery }): Detail {
  const range = resolve(query.range);
  const cuts = blockCuts(cut(state, range, query.until_ms), query.block).filter(
    (c) => JSON.stringify(c.who?.key) === JSON.stringify(query.key),
  );
  const rows = [...grouped(cuts, (c) => pageName(c)).entries()]
    .map(([title, group]) => ({
      title,
      url: group[0]?.segment.page?.url ?? null,
      ...totals(group),
    }))
    .sort(byUsed);
  return { range, entries: rows.slice(0, query.limit), total: rows.length };
}

export function pageName(c: Cut): string {
  const { page, app } = c.segment;
  if (page) return page.title;
  const project = ["main", "notes", "report", "untitled", "level 3"];
  const at = Math.floor(c.segment.start / 900_000) % project.length;
  return `${project[at] ?? "main"} - ${app?.name ?? ""}`;
}

function bars(cuts: Cut[]): StripBar[] {
  const out: StripBar[] = [];
  for (const c of cuts) {
    const state = c.segment.state;
    const prev = last(out);
    if (prev?.state === state && prev.end_ms === c.start) prev.end_ms = c.end;
    else out.push({ start_ms: c.start, end_ms: c.end, state });
  }
  return out;
}

function oneDay(day: string): TimeRange {
  return { from_ms: dayStart(day), to_ms: dayStart(addDays(day, 1)) };
}

function strips(state: State, a: Args<"stats_strips">) {
  const range = resolve(a.range);
  const days: DayStrip[] = daysIn(range).map((day) => ({
    day,
    range: oneDay(day),
    bars: bars(cut(state, oneDay(day), a.untilMs)),
  }));
  return { range, days };
}

function days(state: State, a: Args<"stats_days">) {
  const range = resolve(a.range);
  return {
    range,
    days: daysIn(range).map((day) => ({
      day,
      range: oneDay(day),
      ...cut(state, oneDay(day), a.untilMs).reduce(add, noTimes()),
    })),
  };
}

const PART = 30 * 60_000;

function stretches(cuts: Cut[]) {
  const parts = grouped(cuts, (c) =>
    c.who && used([c]) > 0 ? Math.floor(c.start / PART) : null,
  );
  return [...parts.values()].map((group) => ({
    start_ms: group[0]?.start ?? 0,
    end_ms: last(group)?.end ?? 0,
    items: topEntries(group).map((e) => ({
      id: e.id,
      key: e.key,
      name: e.name,
      used_ms: e.used_ms,
    })),
  }));
}

function rail(state: State, a: Args<"stats_rail">) {
  const range = resolve(a.range);
  const playing = state.world.playing
    .filter((p) => p.end > range.from_ms && p.start < range.to_ms)
    .map((p) => ({ start_ms: p.start, end_ms: p.end, watched: p.watched }));
  return {
    range,
    stretches: stretches(cut(state, range, a.untilMs)),
    background: playing,
  };
}

export const statsCommands = {
  stats_summary: summary,
  stats_background: background,
  stats_blocks: blocks,
  stats_top: top,
  stats_block_detail: detail,
  stats_strips: strips,
  stats_days: days,
  stats_rail: rail,
  stats_current_day: (state: State) => dayOf(state.now),
};
