import { useCallback, useEffect, useEffectEvent, useState } from "react";
import { toApiError, type DayKey, type Live, type RangeArg } from "../api";
import { rangeArg, type RangeKind } from "../range";
import { fitsUntil, queryUntil } from "./live";
import { useLate } from "../shell/useLate";
import { useLiveSelect } from "./useLive";

/**
 * What one card asks the database for, and how it adds the live time to the
 * answer (task R.17.5). Each card has its own: it is drawn when its own part
 * changes, not when another card's does.
 */
export interface CardQuery<Stored, Shown> {
  /** Asks for the stored part, cut at `until` (the settled point) or not. */
  fetch: (range: RangeArg, until: number | null) => Promise<Stored>;
  /** Where the range of the answer ends (ms). */
  rangeTo: (stored: Stored) => number;
  /** The stored part plus the live time after it; `live` fits it. */
  combine: (stored: Stored, live: Live | null) => Shown;
}

interface Answer<Stored> {
  /** The range and options it was asked for. */
  key: string;
  untilMs: number | null;
  stored: Stored;
}

/** What a card gets: the range and, if it has any, what else it asks by. */
export interface CardRange {
  kind: RangeKind;
  /** `null` until the current day is known: nothing is asked. */
  day: DayKey | null;
  /** Part of the key: a new value asks again (a list's page size). */
  extra?: string;
  /** `false`: the card asks for nothing (a month has no strips). */
  enabled?: boolean;
}

/** `now`, else the last result; another range's stays for a moment only. */
function useKept<Shown>(now: Shown | null, range: string): Shown | null {
  const [last, setLast] = useState({ of: range, shown: now });
  if (now !== null && now !== last.shown) setLast({ of: range, shown: now });
  const old = now === null && last.of !== range;
  const late = useLate(old ? range : null);
  return now ?? (late ? null : last.shown);
}

/**
 * The stored part of a card's stats with the live time added.
 *
 * The stored part is asked for up to the live snapshot's settled point, and
 * the live time after it is added; it is asked again only when that point
 * moves (each 10 s flush), the range changes, or the poll says so (no live
 * events). While an answer is in flight the last combined result stays, so
 * totals never dip or count time twice. The card is drawn again only when
 * the combined result is not the same as before.
 */
export function useCardStats<Stored, Shown>(
  query: CardQuery<Stored, Shown>,
  range: CardRange,
): { value: Shown | null; error: string | null } {
  const { kind, day, extra = "", enabled = true } = range;
  const shownRange = `${kind}:${day ?? ""}`;
  const key = `${shownRange}:${extra}`;
  const [answer, setAnswer] = useState<Answer<Stored> | null>(null);
  const [error, setError] = useState<string | null>(null);

  const settled = useLiveSelect((s) => s.live?.settled_ms ?? null);
  const polls = useLiveSelect((s) => s.polls);
  const rangeTo = answer?.key === key ? query.rangeTo(answer.stored) : null;
  const until = queryUntil(settled, rangeTo);

  const ask = useEffectEvent((arg: RangeArg, atUntil: number | null) =>
    query.fetch(arg, atUntil),
  );
  useEffect(() => {
    if (day === null || !enabled) return;
    let cancelled = false;
    ask(rangeArg(kind, day), until).then(
      (stored) => {
        if (cancelled) return;
        setAnswer({ key, untilMs: until, stored });
        setError(null);
      },
      (e: unknown) => {
        if (!cancelled) setError(toApiError(e).message);
      },
    );
    return () => {
      cancelled = true;
    };
  }, [kind, day, key, enabled, until, polls]);

  // Stored + live when they fit; else the last combined result.
  const combine = useCallback(
    (s: { live: Live | null }): Shown | null =>
      answer?.key === key &&
      fitsUntil(answer.untilMs, query.rangeTo(answer.stored), s.live)
        ? query.combine(answer.stored, s.live)
        : null,
    [answer, key, query],
  );
  const combined = useLiveSelect(combine);
  const kept = useKept(combined, shownRange);
  // A card that asks for nothing shows nothing, not the last range's result.
  return { value: enabled ? kept : null, error };
}
