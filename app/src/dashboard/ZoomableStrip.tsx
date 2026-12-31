import type { RefObject } from "react";
import type { DayStrip as DayStripData, TimelinePiece } from "../api";
import { Picked, Tip } from "../strip/Marks";
import { pan, ticks, zoomAt, type Span } from "../strip/span";
import { useGestures } from "../strip/useGestures";
import { DayStrip } from "./DayStrip";
import { useStretches } from "./useStretches";
import { tickTime } from "../clock";
import { type HourTick } from "./strip";

/** The hour labels of a zoomed strip. */
export function zoomedTicks(span: Span, day: Span): HourTick[] {
  return ticks(span, day).map((t) => ({
    x: (t - span.lo) / (span.hi - span.lo),
    label: tickTime(t),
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
  /** The day's pieces: what the pointer is on, as on the Timeline. */
  pieces: TimelinePiece[];
  onPick: (piece: TimelinePiece) => void;
}) {
  const { strip, day, label, avoid, onSpan, pieces, onPick } = props;
  const span = { lo: strip.range.from_ms, hi: strip.range.to_ms };
  const width = span.hi - span.lo;
  const stretch = useStretches(pieces, span, day, { onSpan, onPick });
  const { ref, marked, handlers } = useGestures({
    span,
    day,
    onSpan,
    onPick: stretch.pick,
  });
  return (
    <div
      ref={ref}
      {...handlers}
      className="strip-zoom"
      onPointerMove={(e) => {
        handlers.onPointerMove(e);
        stretch.hover(e);
      }}
      onPointerLeave={stretch.leave}
      onKeyDownCapture={(e) => {
        const next = zoomKey(e.key, e.shiftKey, span, day);
        if (next === null) {
          stretch.onKey(e);
          return;
        }
        e.preventDefault();
        e.stopPropagation();
        onSpan(next);
      }}
    >
      <DayStrip
        strip={strip}
        label={label}
        avoid={avoid}
        hushed={stretch.shown !== null}
      />
      <Picked shown={stretch.shown} span={span} />
      {stretch.shown && <Tip shown={stretch.shown} span={span} />}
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
