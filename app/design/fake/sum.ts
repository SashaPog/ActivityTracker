import type { TimeRange, Times } from "../../src/api/generated";
import type { Segment } from "../data/world";
import type { State } from "./state";
import { whoIs, type Who } from "./who";

/** A segment cut to a range, with what it is called. */
export interface Cut {
  start: number;
  end: number;
  segment: Segment;
  who: Who | null;
}

function firstAfter(segments: Segment[], at: number): number {
  let low = 0;
  let high = segments.length;
  while (low < high) {
    const mid = (low + high) >> 1;
    if (segments[mid].end <= at) low = mid + 1;
    else high = mid;
  }
  return low;
}

export function cut(state: State, range: TimeRange, until?: number | null) {
  const to = Math.min(range.to_ms, until ?? range.to_ms);
  const { segments } = state.world;
  const out: Cut[] = [];
  for (let i = firstAfter(segments, range.from_ms); i < segments.length; i++) {
    const segment = segments[i];
    if (segment.start >= to) break;
    const { app, site, page } = segment;
    out.push({
      start: Math.max(segment.start, range.from_ms),
      end: Math.min(segment.end, to),
      segment,
      who: app ? whoIs(state, { app, site, page }) : null,
    });
  }
  return out;
}

export const noTimes = (): Times => ({
  active_ms: 0,
  passive_ms: 0,
  afk_ms: 0,
  used_ms: 0,
});

/** Adds a stretch of used time; away and desktop are not used. */
export function add(times: Times, c: Cut): Times {
  const { state } = c.segment;
  if (state === "away" || state === "desktop") return times;
  const ms = c.end - c.start;
  times[`${state}_ms`] += ms;
  times.used_ms += ms;
  return times;
}

export function totals(cuts: Cut[]): Times {
  return cuts.reduce(add, noTimes());
}

/** The cuts put together by a key; those without one are left out. */
export function grouped<K>(cuts: Cut[], keyOf: (c: Cut) => K | null) {
  const groups = new Map<K, Cut[]>();
  for (const c of cuts) {
    const key = keyOf(c);
    if (key === null) continue;
    const group = groups.get(key);
    if (group) group.push(c);
    else groups.set(key, [c]);
  }
  return groups;
}

export const used = (cuts: Cut[]) => totals(cuts).used_ms;

export const byUsed = <T extends { used_ms: number }>(a: T, b: T) =>
  b.used_ms - a.used_ms;
