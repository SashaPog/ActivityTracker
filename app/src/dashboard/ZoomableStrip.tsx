import type { RefObject } from "react";
import type { DayStrip as DayStripData } from "../api";
import { pan, ticks, zoomAt, type Span } from "../strip/span";
import { useGestures } from "../strip/useGestures";
import { DayStrip } from "./DayStrip";
import { localTime, type HourTick } from "./strip";

/** The hour labels of a zoomed strip. */
export function zoomedTicks(span: Span, day: Span): HourTick[] {
  return ticks(span, day).map((t) => ({
    x: (t - span.lo) / (span.hi - span.lo),
    label: localTime(t),
  }));
}

/** + and - zoom, Shift with an arrow pans; the arrows alone step the bars. */
function zoomKey(key: string, shift: boolean, span: Span, day: Span) {
  const middle = (span.lo + span.hi) / 2;
  const step = (span.hi - span.lo) / 10;
  if (key === "+") return zoomAt(span, day, middle, 0.8);
  if (key === "-") return zoomAt(span, day, middle, 1.25);
  if (!shift) return null;
  if (key === "ArrowLeft") return pan(span, day, -step);
  return key === "ArrowRight" ? pan(span, day, step) : null;
}

/**
 * The strip of one day that the wheel zooms and dragging pans, as on the
 * Timeline. `strip` shows what is in view; `day` bounds it.
 */
export function ZoomableStrip(props: {
  strip: DayStripData;
  day: Span;
  label: string;
  avoid?: RefObject<HTMLElement | null>;
  onSpan: (span: Span) => void;
}) {
  const { strip, day, label, avoid, onSpan } = props;
  const span = { lo: strip.range.from_ms, hi: strip.range.to_ms };
  const width = span.hi - span.lo;
  const { ref, marked, handlers } = useGestures({
    span,
    day,
    onSpan,
    onPick: () => undefined,
  });
  return (
    <div
      ref={ref}
      {...handlers}
      className="strip-zoom"
      onKeyDownCapture={(e) => {
        const next = zoomKey(e.key, e.shiftKey, span, day);
        if (next === null) return;
        e.preventDefault();
        e.stopPropagation();
        onSpan(next);
      }}
    >
      <DayStrip strip={strip} label={label} avoid={avoid} />
      {marked && (
        <span
          className="strip-mark"
          style={{
            left: `${String(((marked.lo - span.lo) / width) * 100)}%`,
            width: `${String(((marked.hi - marked.lo) / width) * 100)}%`,
          }}
        />
      )}
    </div>
  );
}
