import { useState, type KeyboardEvent, type PointerEvent } from "react";
import type { Category, TimelinePiece } from "../../api";
import { localTime } from "../../dashboard/strip";
import { Bars, place } from "./Lane";
import { bars, colorOf, type Bar, type ColorBy } from "./pieces";
import { ticks, zoomAt, type Span } from "./span";
import { pieceLines } from "./text";
import { useGestures } from "./useGestures";

interface StripsProps {
  pieces: TimelinePiece[];
  categories: Category[];
  by: ColorBy;
  span: Span;
  day: Span;
  onSpan: (span: Span) => void;
  onPick: (piece: TimelinePiece) => void;
}

/** The bar at `t`, if one is drawn there. */
const barAt = (found: Bar[], t: number) =>
  found.find((b) => t >= b.start_ms && t < b.end_ms);

/** The arrows step through the bars, Enter opens one, + and - zoom. */
function onKey(
  e: KeyboardEvent,
  props: StripsProps,
  main: Bar[],
  at: [Bar | null, (bar: Bar | null) => void],
) {
  const [shown, show] = at;
  const { span, day, onSpan, onPick } = props;
  const index = shown
    ? main.findIndex((b) => b.start_ms === shown.start_ms)
    : -1;
  const step = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
  const zoom = { "+": 0.8, "-": 1.25 }[e.key];
  if (step !== undefined) {
    const from = index < 0 && step < 0 ? main.length : index;
    show(main[Math.min(Math.max(from + step, 0), main.length - 1)] ?? null);
  } else if (zoom !== undefined)
    onSpan(zoomAt(span, day, (span.lo + span.hi) / 2, zoom));
  else if (e.key === "Enter" && shown) onPick(shown.piece);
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

/** What a bar was, floating under it; it stays inside the strip. */
function Tip({ bar, span }: { bar: Bar; span: Span }) {
  const middle = (bar.start_ms + bar.end_ms) / 2;
  const at = place(middle, middle, span).left as string;
  return (
    <div
      className="tl-tip"
      role="tooltip"
      aria-live="polite"
      style={{ left: at, transform: `translateX(-${at})` }}
    >
      {pieceLines(bar.piece).join("\n")}
    </div>
  );
}

/** One strip per layer: the main one, and the background below it. */
export function Strips(props: StripsProps) {
  const { pieces, categories, by, span, day, onSpan, onPick } = props;
  const [shown, setShown] = useState<Bar | null>(null);
  const color = (p: TimelinePiece) => colorOf(p, by, categories);
  const main = bars(
    pieces.filter((p) => p.layer === "main"),
    span,
    color,
  );
  const behind = bars(
    pieces.filter((p) => p.layer !== "main"),
    span,
    color,
  );
  const away = pieces.filter(
    (p) =>
      p.layer === "main" &&
      p.state === "away" &&
      p.end_ms > span.lo &&
      p.start_ms < span.hi,
  );
  const { ref, handlers } = useGestures({
    span,
    day,
    onSpan,
    onPick: (t) => {
      const bar = barAt(main, t);
      if (bar) onPick(bar.piece);
    },
  });
  const hover = (e: PointerEvent<HTMLDivElement>) => {
    handlers.onPointerMove(e);
    const box = e.currentTarget.getBoundingClientRect();
    const part = (e.clientX - box.left) / box.width;
    setShown(barAt(main, span.lo + part * (span.hi - span.lo)) ?? null);
  };
  return (
    <div className="tl-strips">
      <div
        ref={ref}
        {...handlers}
        onPointerMove={hover}
        onPointerLeave={() => {
          setShown(null);
        }}
        onKeyDown={(e) => {
          onKey(e, props, main, [shown, setShown]);
        }}
        className="tl-lanes"
        role="group"
        aria-label="Strips: arrow keys step through the bars, Enter opens one"
        tabIndex={0}
      >
        <div className="tl-lane main">
          <Bars bars={main} span={span} picked={shown?.start_ms} />
          <MinuteGrid span={span} />
          {away.map((p) => (
            <span
              key={p.start_ms}
              className="tl-away"
              style={place(p.start_ms, p.end_ms, span)}
            >
              Away
            </span>
          ))}
        </div>
        <div className="tl-lane behind" aria-label="Background">
          <Bars bars={behind} span={span} />
        </div>
      </div>
      {shown && <Tip bar={shown} span={span} />}
      <Axis span={span} day={day} />
    </div>
  );
}
