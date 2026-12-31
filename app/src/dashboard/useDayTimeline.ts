import { useEffect, useState } from "react";
import { statsTimeline, type DayKey, type Timeline } from "../api";
import { timelineWithLive } from "./timelineLive";
import { useCardStats, type CardQuery } from "./useCardStats";

/**
 * How often a day is asked again even if the settled point stands still, as
 * while time is tentative: what plays behind is not in the live pieces.
 */
const REFRESH_MS = 10_000;

const query: CardQuery<Timeline, Timeline> = {
  // Not cut here: the live time takes the place of what is after `until`.
  fetch: (range) => statsTimeline(range),
  rangeTo: (t) => t.range.to_ms,
  combine: timelineWithLive,
};

function useTicks(ms: number): number {
  const [ticks, setTicks] = useState(0);
  useEffect(() => {
    const id = setInterval(() => {
      setTicks((n) => n + 1);
    }, ms);
    return () => {
      clearInterval(id);
    };
  }, [ms]);
  return ticks;
}

/** The pieces of `day` up to this second; `changes` asks for them again. */
export function useDayTimeline(day: DayKey | null, changes: number) {
  const ticks = useTicks(REFRESH_MS);
  return useCardStats(query, {
    kind: "day",
    day,
    extra: `${String(changes)}:${String(ticks)}`,
    enabled: day !== null,
  });
}
