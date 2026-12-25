import {
  statsBackground,
  statsBlocks,
  statsStrips,
  statsSummary,
  statsTop,
  type Background,
  type Block,
  type Blocks,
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
  stripsWithLive,
  summaryWithLive,
} from "./withLive";
import type { CardQuery } from "./useCardStats";

/** Sites listed in the Browser block (task 4.6, mockup). */
export const TOP_SITES = 4;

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

/** The Browser block's top sites, and the one in front if it is listed. */
export const sitesQuery: CardQuery<Top, { top: Top; current: string | null }> =
  {
    fetch: (range, until) =>
      once("sites", range, until, () =>
        statsTop(range, "browser", TOP_SITES, until),
      ),
    rangeTo: (t) => t.range.to_ms,
    combine: (top, live) => topWithLive(top, live, "browser"),
  };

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
