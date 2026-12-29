import type {
  Commands,
  Report,
  ReportDetail,
  ReportRow,
} from "../../src/api/generated";
import { addDays, dayOf, dayStart, mondayOf } from "../data/time";
import { focusSessions, gameRuns, heat, switchesIn } from "./pages";
import { categoryTimes, levelTimes } from "./categories";
import type { State } from "./state";
import { cut, grouped, totals, used, type Cut } from "./sum";

const weekRange = (monday: string) => ({
  from_ms: dayStart(monday),
  to_ms: dayStart(addDays(monday, 7)),
});

const daysOf = (monday: string) =>
  Array.from({ length: 7 }, (_, i) => addDays(monday, i));

const dayCuts = (state: State, day: string) =>
  cut(state, { from_ms: dayStart(day), to_ms: dayStart(addDays(day, 1)) });

function reportTotals(cuts: Cut[]) {
  const t = totals(cuts);
  return { ...t };
}

function topRows(now: Cut[], before: Cut[], block: string): ReportRow[] {
  const inBlock = (cuts: Cut[]) =>
    grouped(cuts, (c) => (c.who?.block === block ? c.who.id : null));
  const earlier = inBlock(before);
  return [...inBlock(now).entries()]
    .map(([id, group]) => {
      const who = group[0]?.who as NonNullable<Cut["who"]>;
      return {
        name: who.name ?? "Private time",
        color: null,
        ms: used(group),
        before_ms: used(earlier.get(id) ?? []),
        kind: who.kind === "alias" ? ("app" as const) : who.kind,
      };
    })
    .sort((a, b) => b.ms - a.ms)
    .slice(0, 10);
}

function categoryRows(state: State, now: Cut[], before: Cut[]) {
  const [here, earlier] = [now, before].map((c) => categoryTimes(state, c));
  const top = state.categories.filter((c) => c.parent === null);
  const of = (times: typeof here, id: number) =>
    times.categories.find((t) => t.id === id)?.total_ms ?? 0;
  return top
    .map((c) => ({
      name: c.name,
      color: c.color,
      ms: of(here, c.id),
      before_ms: of(earlier, c.id),
      kind: null,
    }))
    .concat({
      name: "Uncategorized",
      color: "#6b6f78",
      ms: here.uncategorized_ms,
      before_ms: earlier.uncategorized_ms,
      kind: null,
    })
    .filter((row) => row.ms > 0)
    .sort((a, b) => b.ms - a.ms);
}

function categories(state: State, monday: string, now: Cut[], before: Cut[]) {
  const earlier = levelTimes(state, before);
  return {
    categories: categoryRows(state, now, before),
    levels: levelTimes(state, now).map((ms, i) => ({
      name: state.levels[i] ?? "",
      color: null,
      ms,
      before_ms: earlier[i] ?? 0,
      kind: null,
    })),
    level_days: daysOf(monday).map((d) => levelTimes(state, dayCuts(state, d))),
  };
}

function detail(
  state: State,
  monday: string,
  now: Cut[],
  before: Cut[],
): ReportDetail {
  const { from_ms, to_ms } = weekRange(monday);
  return {
    blocks: ["browser", "apps", "games"].map((block) => ({
      block,
      entries: topRows(now, before, block),
    })),
    sessions: gameRuns(now).map(({ run, time }) => ({ ...run, time })),
    heat: heat(state, from_ms, to_ms).days,
    switches: daysOf(monday).map((d) => switchesIn(dayCuts(state, d))),
  };
}

function longest(state: State, cuts: Cut[]) {
  const sessions = focusSessions(state, cuts).sort(
    (a, b) => b.end_ms - b.start_ms - (a.end_ms - a.start_ms),
  );
  const best = sessions[0];
  if (sessions.length === 0) return null;
  const { start_ms, end_ms, name } = best;
  return { start_ms, end_ms, name };
}

function report(state: State, a: Commands["report_get"]["args"]): Report {
  const last = addDays(mondayOf(dayOf(state.now)), -7);
  const monday = a.week ? mondayOf(a.week) : last;
  const range = weekRange(monday);
  const now = cut(state, range);
  const before = cut(state, weekRange(addDays(monday, -7)));
  const first = state.world.segments[0]?.start ?? state.now;
  return {
    week: monday,
    start_ms: range.from_ms,
    end_ms: range.to_ms,
    older: first < range.from_ms,
    newer: monday < last,
    totals: reportTotals(now),
    before: reportTotals(before),
    days: daysOf(monday).map((day) => ({
      day,
      used_ms: used(dayCuts(state, day)),
    })),
    focus: longest(state, now),
    categories: categories(state, monday, now, before),
    detail: a.detailed ? detail(state, monday, now, before) : null,
  };
}

export const reportCommands = { report_get: report };
