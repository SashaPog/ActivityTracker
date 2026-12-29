import { useMemo, type RefObject } from "react";
import type { DayStrip as DayStripData, StripState } from "../api";
import { formatDuration } from "../format";
import { smoothBars } from "./smooth";
import { STRIP_STATES, stripRects } from "./strip";
import { useStripChart } from "./useStripChart";
import { useStripTooltip } from "./useStripTooltip";

/**
 * One day as a strip of bars colored by state (ECharts custom series).
 * The bars are smoothed for display; the tooltip shows the exact bar
 * nearest the cursor. Time with no data shows the hatched track
 * (`.day-strip`); the rest of today after now is plain track.
 */
export function DayStrip({
  strip,
  label,
  mini = false,
  avoid,
  hushed = false,
}: {
  strip: DayStripData;
  /** Accessible name, e.g. "Mon 7". */
  label: string;
  /** A thin strip, as in the week view. */
  mini?: boolean;
  /** An element above the strip the tooltip must not cover (the legend). */
  avoid?: RefObject<HTMLElement | null>;
  /** Someone else says what is under the pointer. */
  hushed?: boolean;
}) {
  // Zoomed in close, every bar is shown as it was.
  const shown = useMemo(
    () => (isClose(strip.range) ? strip.bars : smoothBars(strip.bars)),
    [strip],
  );
  const el = useStripChart(strip, shown);
  const { tip, tipEl, align, onMove, onLeave, onKeyDown } = useStripTooltip(
    strip,
    shown,
    avoid,
  );

  return (
    <div
      className="strip-wrap"
      role="group"
      aria-label={`${label}: details by bar (arrow keys)`}
      tabIndex={0}
      onMouseMove={onMove}
      onMouseLeave={onLeave}
      onKeyDown={onKeyDown}
      onBlur={onLeave}
    >
      <div
        ref={el}
        className={mini ? "day-strip mini" : "day-strip"}
        role="img"
        aria-label={`${label}: ${rectsSummary(strip)}`}
      />
      {tip && !hushed && (
        <div
          ref={tipEl}
          className={`strip-tooltip ${align}${tip.below ? " below" : ""}`}
          role="tooltip"
          aria-live="polite"
          style={{ left: `${String(tip.x)}px` }}
        >
          {tip.text}
        </div>
      )}
    </div>
  );
}

const isClose = ({ from_ms, to_ms }: DayStripData["range"]) =>
  to_ms - from_ms <= 3 * 3_600_000;

/** Screen-reader text: total time per state on the strip (exact bars). */
function rectsSummary(strip: DayStripData): string {
  const totals = new Map<StripState, number>();
  for (const r of stripRects(strip)) {
    totals.set(r.state, (totals.get(r.state) ?? 0) + r.end_ms - r.start_ms);
  }
  if (totals.size === 0) return "no data";
  return STRIP_STATES.filter((s) => totals.has(s.state))
    .map((s) => `${s.label} ${formatDuration(totals.get(s.state) ?? 0)}`)
    .join(", ");
}
