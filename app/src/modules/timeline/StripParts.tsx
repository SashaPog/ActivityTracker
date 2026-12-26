import type { TimelinePiece } from "../../api";
import { localTime } from "../../dashboard/strip";
import { ticks, type Span } from "../../strip/span";
import { place } from "./Lane";
import { pieceLines } from "./text";

export function Axis({ span, day }: { span: Span; day: Span }) {
  return (
    <div className="tl-axis" aria-hidden="true">
      {ticks(span, day).map((t) => (
        <span key={t} style={{ left: place(t, t, span).left }}>
          {localTime(t)}
        </span>
      ))}
    </div>
  );
}

/** Up to this width a line marks every minute. */
const GRID_UP_TO_MS = 3 * 3_600_000;

export function MinuteGrid({ span }: { span: Span }) {
  const width = span.hi - span.lo;
  if (width > GRID_UP_TO_MS) return null;
  return (
    <div
      className="tl-grid"
      style={{ backgroundSize: `${String((60_000 / width) * 100)}% 100%` }}
    />
  );
}

export const inView = (p: TimelinePiece, span: Span) =>
  p.end_ms > span.lo && p.start_ms < span.hi;

/** The frame of the stretch the tooltip is about. */
export function Picked(props: { shown: TimelinePiece | null; span: Span }) {
  const { shown, span } = props;
  if (shown === null || !inView(shown, span)) return null;
  return (
    <span
      className="tl-picked"
      style={place(shown.start_ms, shown.end_ms, span)}
    />
  );
}

/** What a stretch was, floating under it; it stays inside the strip. */
export function Tip({ shown, span }: { shown: TimelinePiece; span: Span }) {
  if (!inView(shown, span)) return null;
  const middle =
    (Math.max(shown.start_ms, span.lo) + Math.min(shown.end_ms, span.hi)) / 2;
  const at = place(middle, middle, span).left as string;
  return (
    <div
      className="tl-tip"
      role="tooltip"
      aria-live="polite"
      style={{ left: at, transform: `translateX(-${at})` }}
    >
      {pieceLines(shown).join("\n")}
    </div>
  );
}
