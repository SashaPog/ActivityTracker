import {
  statsBackground,
  statsBlocks,
  statsDays,
  statsRail,
  statsStrips,
  statsSummary,
  statsTop,
  type Background,
  type Block,
  type Blocks,
  type Days,
  type DayTotals,
  type Rail,
  type DayStrip,
  type RangeArg,
  type Strips,
  type Summary,
  type Top,
} from "../api";
import { topWithLive, type ShownBlockTotals, type ShownSummary } from "./live";
import {
  backgroundWithLive,
  blockWithLive,
  daysWithLive,
  stripsWithLive,
  summaryWithLive,
} from "./withLive";
import type { CardQuery } from "./useCardStats";

/** Entries a block lists in Compact (SPEC §9.2). */
export const TOP_ROWS = 3;

/** And in Intermediate (task 7.4): what the query asks for. */
export const MOST_ROWS = 5;

/** Asks that run at the same time with the same arguments are one ask. */
const inFlight = new Map<string, Promise<unknown>>();

function once<T>(
  name: string,
  range: RangeArg,
  until: number | null,
  ask: () => Promise<T>,
): Promise<T> {
  const key = `${name}:${JSON.stringify(range)}:${String(until)}`;
  const running = inFlight.get(key) as Promise<T> | undefined;
  if (running) return running;
  const started = ask().finally(() => {
    inFlight.delete(key);
  });
  inFlight.set(key, started);
  return started;
}

export const summaryQuery: CardQuery<Summary, ShownSummary> = {
  fetch: (range, until) =>
    once("summary", range, until, () => statsSummary(range, until)),
  rangeTo: (s) => s.range.to_ms,
  combine: summaryWithLive,
};

/** The totals of one block: the three blocks share one ask. */
export function blockQuery(block: Block): CardQuery<Blocks, ShownBlockTotals> {
  return {
    fetch: (range, until) =>
      once("blocks", range, until, () => statsBlocks(range, until)),
    rangeTo: (b) => b.range.to_ms,
    combine: (b, live) =>
      blockWithLive(b[block], { block, range: b.range }, live),
  };
}

type TopQuery = CardQuery<Top, { top: Top; current: string | null }>;

const topQuery = (block: Block): TopQuery => ({
  fetch: (range, until) =>
    once(`top:${block}`, range, until, () =>
      statsTop(range, block, MOST_ROWS, until),
    ),
  rangeTo: (t) => t.range.to_ms,
  combine: (top, live) => topWithLive(top, live, block),
});

const TOP_QUERIES = {
  browser: topQuery("browser"),
  games: topQuery("games"),
  apps: topQuery("apps"),
};

/** A block's top entries, asked once for its list and the summary. */
export const blockTopQuery = (block: Block): TopQuery => TOP_QUERIES[block];

export const stripsQuery: CardQuery<Strips, DayStrip[]> = {
  fetch: (range, until) =>
    once("strips", range, until, () => statsStrips(range, until)),
  rangeTo: (s) => s.range.to_ms,
  combine: (s, live) => stripsWithLive(s.days, s.range, live),
};

export const backgroundQuery: CardQuery<Background, Background> = {
  fetch: (range, until) =>
    once("background", range, until, () => statsBackground(range, until)),
  rangeTo: (b) => b.range.to_ms,
  combine: backgroundWithLive,
};

/** The stretches of a day; the live part of the rail is its strip. */
export const railQuery: CardQuery<Rail, Rail> = {
  fetch: (range, until) =>
    once("rail", range, until, () => statsRail(range, until)),
  rangeTo: (r) => r.range.to_ms,
  combine: (r) => r,
};

export const daysQuery: CardQuery<Days, DayTotals[]> = {
  fetch: (range, until) =>
    once("days", range, until, () => statsDays(range, until)),
  rangeTo: (d) => d.range.to_ms,
  combine: daysWithLive,
};
