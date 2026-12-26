import { useState, type KeyboardEvent, type PointerEvent } from "react";
import type { Category, TimelinePiece } from "../../api";
import { localTime } from "../../dashboard/strip";
import { Bars, place } from "./Lane";
import { Legend } from "./Legend";
import {
  bars,
  colorOf,
  stretchAt,
  wholeStretches,
  type ColorBy,
} from "./pieces";
import { ticks, zoomAt, type Span } from "../../strip/span";
import { pieceLines } from "./text";
import { useGestures } from "../../strip/useGestures";

interface StripsProps {
  pieces: TimelinePiece[];
  categories: Category[];
  by: ColorBy;
  span: Span;
  day: Span;
  onSpan: (span: Span) => void;
  onPick: (piece: TimelinePiece) => void;
}

/** The arrows step through the stretches, Enter opens, + and - zoom. */
function onKey(
  e: KeyboardEvent,
  props: StripsProps,
  main: TimelinePiece[],
  at: [TimelinePiece | null, (shown: TimelinePiece | null) => void],
) {
  const [shown, show] = at;
  const { span, day, onSpan, onPick } = props;
  const index = shown
    ? main.findIndex((s) => s.start_ms === shown.start_ms)
    : -1;
  const step = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
  const zoom = { "+": 0.8, "-": 1.25 }[e.key];
  if (step !== undefined) {
    const from = index < 0 && step < 0 ? main.length : index;
    show(main[Math.min(Math.max(from + step, 0), main.length - 1)] ?? null);
  } else if (zoom !== undefined)
    onSpan(zoomAt(span, day, (span.lo + span.hi) / 2, zoom));
  else if (e.key === "Enter" && shown) onPick(shown);
  else return;
  e.preventDefault();
}

function Axis({ span, day }: { span: Span; day: Span }) {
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

function MinuteGrid({ span }: { span: Span }) {
  const width = span.hi - span.lo;
  if (width > GRID_UP_TO_MS) return null;
  return (
    <div
      className="tl-grid"
      style={{ backgroundSize: `${String((60_000 / width) * 100)}% 100%` }}
    />
  );
}

/** What a stretch was, floating under it; it stays inside the strip. */
function Tip({ shown, span }: { shown: TimelinePiece; span: Span }) {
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

const BACKGROUND = [
  ["bg_watch", "Background video"],
  ["bg_audio", "Background sound"],
] as const;

/** How close to a stretch the pointer still means it, as a part of the span. */
const SLACK = 1 / 300;

function useStrips(props: StripsProps) {
  const { pieces, categories, by, span, day, onSpan, onPick } = props;
  const [shown, setShown] = useState<TimelinePiece | null>(null);
  const color = (p: TimelinePiece) => colorOf(p, by, categories);
  const ofLayer = (layer: TimelinePiece["layer"]) =>
    pieces.filter((p) => p.layer === layer);
  const main = wholeStretches(ofLayer("main"));
  const at = (t: number) => stretchAt(main, t, (span.hi - span.lo) * SLACK);
  const { ref, handlers } = useGestures({
    span,
    day,
    onSpan,
    onPick: (t) => {
      const found = at(t);
      if (found) onPick(found);
    },
  });
  const hover = (e: PointerEvent<HTMLDivElement>) => {
    handlers.onPointerMove(e);
    const box = e.currentTarget.getBoundingClientRect();
    const part = (e.clientX - box.left) / box.width;
    setShown(at(span.lo + part * (span.hi - span.lo)) ?? null);
  };
  const lanes = {
    ref,
    ...handlers,
    onPointerMove: hover,
    onPointerLeave: () => {
      setShown(null);
    },
    onKeyDown: (e: KeyboardEvent) => {
      onKey(e, props, main, [shown, setShown]);
    },
  };
  return { shown, lanes, main: bars(ofLayer("main"), span, color), ofLayer };
}

/** One strip for what was in front, and one below for each background layer. */
export function Strips(props: StripsProps) {
  const { pieces, categories, by, span, day } = props;
  const { shown, lanes, main, ofLayer } = useStrips(props);
  const color = (p: TimelinePiece) => colorOf(p, by, categories);
  // Where the future starts, as of opening the day.
  const [now] = useState(() => Date.now());
  return (
    <div className="tl-strips">
      <div
        {...lanes}
        className="tl-lanes"
        role="group"
        aria-label="Strips: arrow keys step through the bars, Enter opens one"
        tabIndex={0}
      >
        <div className="tl-lane front">
          <Bars bars={main} span={span} />
          {now < span.hi && (
            <span className="tl-future" style={place(now, day.hi, span)} />
          )}
          <MinuteGrid span={span} />
          {shown && (
            <span
              className="tl-picked"
              style={place(shown.start_ms, shown.end_ms, span)}
            />
          )}
        </div>
        {BACKGROUND.map(([layer, name]) => {
          const found = bars(ofLayer(layer), span, color);
          if (found.length === 0) return null;
          return (
            <div key={layer} className="tl-lane behind" aria-label={name}>
              <Bars bars={found} span={span} />
            </div>
          );
        })}
      </div>
      {shown && <Tip shown={shown} span={span} />}
      <Axis span={span} day={day} />
      <Legend by={by} categories={categories} pieces={pieces} />
    </div>
  );
}
