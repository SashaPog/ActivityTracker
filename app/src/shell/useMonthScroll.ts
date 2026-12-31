import { useEffect, useRef, useState } from "react";
import type { DayKey } from "../api";
import { monthAt, monthTop, scrolled, turned } from "./monthWeeks";

/** Wheel travel for a week: less than a notch, so each notch is a week. */
const WEEK_PX = 50;
/** Firefox-like wheels count lines, not pixels. */
const LINE_PX = 33;

/**
 * Where a calendar stands: the wheel over `box` moves it by weeks, the arrows
 * (`turn`) to the starts of months. It opens on `day`'s month.
 */
export function useMonthScroll(day: DayKey, today: DayKey | null) {
  const [top, setTop] = useState(() => monthTop(day));
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const el = box.current;
    if (el === null) return;
    let travel = 0;
    const wheel = (e: WheelEvent) => {
      // The page under the calendar stays.
      e.preventDefault();
      travel += e.deltaY * (e.deltaMode === 0 ? 1 : LINE_PX);
      if (Math.abs(travel) < WEEK_PX) return;
      const way = Math.sign(travel);
      travel = 0;
      setTop((now) => scrolled(now, way, today));
    };
    el.addEventListener("wheel", wheel, { passive: false });
    return () => {
      el.removeEventListener("wheel", wheel);
    };
  }, [today]);
  const scroll = {
    top,
    month: monthAt(top),
    turn: (by: 1 | -1) => {
      setTop((now) => turned(now, by));
    },
    atEnd: today !== null && top >= monthTop(today),
  };
  return { box, scroll };
}

export type MonthScroll = ReturnType<typeof useMonthScroll>["scroll"];
