import { place } from "../../strip/Marks";
import { localTime } from "../../dashboard/strip";
import { ticks, type Span } from "../../strip/span";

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
