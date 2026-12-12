import { useEffect, useMemo, useRef, useState } from "react";
import {
  liveNow,
  onLive,
  statsBackground,
  statsBlocks,
  statsStrips,
  statsSummary,
  statsTop,
  toApiError,
  type DayKey,
  type Live,
  type RangeArg,
} from "../api";
import type { RangeKind } from "../range";
import {
  fits,
  queryUntil,
  withLive,
  type Queried,
  type ShownStats,
} from "./live";

/** Without live events for this long, the dashboard polls instead. */
const LIVE_STALE_MS = 5_000;
/** The polling period then (and before the first live event). */
const POLL_MS = 10_000;
/** Sites listed in the Browser block (task 4.6, mockup). */
export const TOP_SITES = 4;

/**
 * The latest `live` event; `null` before the first one and once none came
 * for {@link LIVE_STALE_MS}. `lastAt` is when the last one came.
 */
function useLive(): { live: Live | null; lastAt: React.RefObject<number> } {
  const [live, setLive] = useState<Live | null>(null);
  const lastAt = useRef(0);
  useEffect(() => {
    const id = setInterval(() => {
      if (Date.now() - lastAt.current > LIVE_STALE_MS) setLive(null);
    }, LIVE_STALE_MS);
    return () => {
      clearInterval(id);
    };
  }, []);
  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let cancelled = false;
    const take = (l: Live) => {
      lastAt.current = Date.now();
      setLive(l);
    };
    // Opening the window or coming back to it shows the time not yet saved
    // at once, without waiting for the next event (task 4.10.1).
    const now = () => {
      liveNow().then(
        (l) => {
          if (!cancelled && l) take(l);
        },
        () => undefined,
      );
    };
    const onVisible = () => {
      if (document.visibilityState === "visible") now();
    };
    now();
    window.addEventListener("focus", now);
    document.addEventListener("visibilitychange", onVisible);
    void onLive(take).then(
      (u) => {
        if (cancelled) u();
        else unlisten = u;
      },
      () => {
        // No event bridge (not running in Tauri): polling only.
      },
    );
    return () => {
      cancelled = true;
      unlisten?.();
      window.removeEventListener("focus", now);
      document.removeEventListener("visibilitychange", onVisible);
    };
  }, []);
  return { live, lastAt };
}

/**
 * What the last stored query asked for: the Detailed lists (task 4.9) ask
 * for the same range and settled point, and re-query when `version` moves
 * (each load: a flush, a poll or a new range).
 */
export interface StatsQuery {
  arg: RangeArg;
  /** Range key (`kind:day`): lists reset when it changes. */
  key: string;
  untilMs: number | null;
  version: number;
}

/**
 * The Compact dashboard's stats for the range of `kind` containing `day`
 * (nothing while `day` is `null`), with live time (task 3.5.1).
 *
 * Stored stats are queried up to the live snapshot's settled point and the
 * live time after it is added; they are re-queried only when that point
 * moves (each 10 s flush) or the range changes, not every second. While a
 * re-query is in flight the last combined result stays on screen, so
 * totals never dip or count time twice. Without live events (none yet, or
 * the event bridge is down) it polls every {@link POLL_MS}.
 */
export function useDashboardStats(
  kind: RangeKind,
  day: DayKey | null,
): {
  stats: ShownStats | null;
  live: Live | null;
  error: string | null;
  query: StatsQuery | null;
} {
  const { live, lastAt } = useLive();
  const [queried, setQueried] = useState<
    (Queried & { key: string; version: number }) | null
  >(null);
  const [error, setError] = useState<string | null>(null);
  const [poll, setPoll] = useState(0);
  const key = `${kind}:${day ?? ""}`;

  // Poll while live events are missing.
  useEffect(() => {
    const id = setInterval(() => {
      if (Date.now() - lastAt.current > LIVE_STALE_MS) setPoll((n) => n + 1);
    }, POLL_MS);
    return () => {
      clearInterval(id);
    };
  }, [lastAt]);

  const rangeTo =
    queried?.key === key ? queried.stats.summary.range.to_ms : null;
  const until = queryUntil(live, rangeTo);

  useEffect(() => {
    if (day === null) return;
    const arg = { kind, day };
    let cancelled = false;
    const load = async () => {
      try {
        const [summary, blocks, strips, sites, background] = await Promise.all([
          statsSummary(arg, until),
          statsBlocks(arg, until),
          kind === "month" ? null : statsStrips(arg, until),
          statsTop(arg, "browser", TOP_SITES, until),
          statsBackground(arg, until),
        ]);
        if (!cancelled) {
          setQueried((q) => ({
            key: `${kind}:${day}`,
            version: (q?.version ?? 0) + 1,
            untilMs: until,
            stats: {
              summary,
              blocks,
              strips: strips?.days ?? [],
              sites,
              background,
            },
          }));
          setError(null);
        }
      } catch (e) {
        if (!cancelled) setError(toApiError(e).message);
      }
    };
    void load();
    return () => {
      cancelled = true;
    };
  }, [kind, day, until, poll]);

  // Stored + live when they fit; else the last combined result.
  const combined = useMemo(() => {
    if (queried === null || queried.key !== key) return null;
    return fits(queried, live) ? withLive(queried.stats, live) : null;
  }, [queried, key, live]);
  const [lastShown, setLastShown] = useState<ShownStats | null>(null);
  if (combined !== null && combined !== lastShown) setLastShown(combined);

  const query = useMemo<StatsQuery | null>(
    () =>
      queried === null || queried.key !== key || day === null
        ? null
        : {
            arg: { kind, day },
            key,
            untilMs: queried.untilMs,
            version: queried.version,
          },
    [queried, key, kind, day],
  );

  return { stats: combined ?? lastShown, live, error, query };
}
