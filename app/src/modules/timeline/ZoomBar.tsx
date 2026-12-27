import type { ReactNode } from "react";
import type { TimelinePiece } from "../../api";
import { activeSpan, type ColorBy } from "./pieces";
import { clampSpan, zoomAt, type Span } from "../../strip/span";

const HOUR_MS = 3_600_000;

interface ZoomProps {
  span: Span;
  day: Span;
  pieces: TimelinePiece[];
  onSpan: (span: Span) => void;
}

/** A span of `hours` around now, or around what is shown on another day. */
function around(hours: number, { span, day }: ZoomProps): Span {
  const now = Date.now();
  const today = now >= day.lo && now < day.hi;
  const width = hours * HOUR_MS;
  const middle = today ? now - width / 2 : (span.lo + span.hi) / 2;
  return clampSpan({ lo: middle - width / 2, hi: middle + width / 2 }, day);
}

const PRESETS: [string, (p: ZoomProps) => Span][] = [
  ["Whole day", (p) => p.day],
  ["Active hours", (p) => clampSpan(activeSpan(p.pieces) ?? p.day, p.day)],
  ["6 h", (p) => around(6, p)],
  ["1 h", (p) => around(1, p)],
];

const ZOOMS: [string, string, number][] = [
  ["Zoom out", "−", 1.6],
  ["Zoom in", "+", 0.6],
];

/** The presets, the zoom buttons and what the strips are colored by. */
export function ZoomBar(
  props: ZoomProps & {
    by: ColorBy;
    /** `null` while there are no categories to color by. */
    onBy: ((by: ColorBy) => void) | null;
    /** What stands first in the row: the choice of view. */
    lead: ReactNode;
  },
) {
  const { span, day, onSpan, by, onBy } = props;
  return (
    <div className="tl-tools">
      {props.lead}
      <div className="segmented" role="group" aria-label="Zoom">
        {PRESETS.map(([label, to]) => (
          <button
            key={label}
            type="button"
            onClick={() => {
              onSpan(to(props));
            }}
          >
            {label}
          </button>
        ))}
      </div>
      {ZOOMS.map(([name, sign, factor]) => (
        <button
          key={name}
          type="button"
          className="control icon"
          aria-label={name}
          onClick={() => {
            onSpan(zoomAt(span, day, (span.lo + span.hi) / 2, factor));
          }}
        >
          {sign}
        </button>
      ))}
      <span className="settings-hint">
        The wheel zooms, dragging pans, Shift + drag zooms into a range.
      </span>
      {onBy && (
        <div className="segmented tl-color" role="group" aria-label="Color">
          {(["category", "state"] as const).map((v) => (
            <button
              key={v}
              type="button"
              aria-pressed={by === v}
              onClick={() => {
                onBy(v);
              }}
            >
              By {v}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
