import { useState, type KeyboardEvent, type PointerEvent } from "react";
import type { Category, TimelinePiece } from "../../api";
import { Bars, place } from "./Lane";
import { Legend } from "./Legend";
import {
  bars,
  colorOf,
  rows,
  stretchAt,
  wholeStretches,
  type ColorBy,
} from "./pieces";
import { panTo, zoomAt, type Span } from "../../strip/span";
import { Axis, inView, MinuteGrid, Picked, Tip } from "./StripParts";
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

/** The stretch one step from the shown one, or the first from either end. */
function stepped(
  main: TimelinePiece[],
  shown: TimelinePiece | null,
  step: number,
): TimelinePiece | null {
  const index = shown
    ? main.findIndex((s) => s.start_ms === shown.start_ms)
    : -1;
  const from = index < 0 && step < 0 ? main.length : index;
  return main[Math.min(Math.max(from + step, 0), main.length - 1)] ?? null;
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
  const step = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
  const zoom = { "+": 0.8, "-": 1.25 }[e.key];
  if (step !== undefined) {
    const next = stepped(main, shown, step);
    // The view follows a step that leaves it.
    if (next && !inView(next, span)) onSpan(panTo(span, day, next.start_ms));
    show(next);
  } else if (zoom !== undefined)
    onSpan(zoomAt(span, day, (span.lo + span.hi) / 2, zoom));
  else if (e.key === "Enter" && shown) onPick(shown);
  else return;
  e.preventDefault();
}

const BACKGROUND = [
  ["bg_watch", "On screen"],
  ["bg_audio", "Sound only"],
] as const;

/** How close to a stretch the pointer still means it, as a part of the span. */
const SLACK = 1 / 300;

type Layer = TimelinePiece["layer"];

/** The lane the pointer is in: its layer and, of a background one, its row. */
function laneAt(target: EventTarget): { layer: Layer; row: number } {
  const lane = (target as Element).closest("[data-layer]");
  return {
    layer: (lane?.getAttribute("data-layer") ?? "main") as Layer,
    row: Number(lane?.getAttribute("data-row") ?? 0),
  };
}

function useStrips(props: StripsProps) {
  const { pieces, categories, by, span, day, onSpan, onPick } = props;
  const [shown, setShown] = useState<TimelinePiece | null>(null);
  const color = (p: TimelinePiece) => colorOf(p, by, categories);
  const ofLayer = (layer: Layer) => pieces.filter((p) => p.layer === layer);
  const at = (t: number, { layer, row }: ReturnType<typeof laneAt>) => {
    const found = ofLayer(layer);
    const lane = layer === "main" ? found : (rows(found)[row] ?? []);
    return stretchAt(wholeStretches(lane), t, (span.hi - span.lo) * SLACK);
  };
  const { ref, marked, handlers } = useGestures({
    span,
    day,
    onSpan,
    onPick: (t) => {
      // What the pointer showed, else what was in front then.
      const found = shown ?? at(t, { layer: "main", row: 0 });
      if (found) onPick(found);
    },
  });
  const hover = (e: PointerEvent<HTMLDivElement>) => {
    handlers.onPointerMove(e);
    const box = e.currentTarget.getBoundingClientRect();
    const part = (e.clientX - box.left) / box.width;
    const t = span.lo + part * (span.hi - span.lo);
    setShown(at(t, laneAt(e.target)) ?? null);
  };
  const lanes = {
    ref,
    ...handlers,
    onPointerMove: hover,
    onPointerLeave: () => {
      setShown(null);
    },
    onKeyDown: (e: KeyboardEvent) => {
      const main = wholeStretches(ofLayer("main"));
      onKey(e, props, main, [shown, setShown]);
    },
  };
  const main = bars(ofLayer("main"), span, color);
  return { shown, marked, lanes, main, ofLayer, color };
}

/** The thin lanes of what ran behind, under their name. */
function Behind(props: {
  layer: Layer;
  name: string;
  pieces: TimelinePiece[];
  color: (piece: TimelinePiece) => string;
  span: Span;
  shown: TimelinePiece | null;
}) {
  const { layer, name, pieces, color, span, shown } = props;
  if (bars(pieces, span, color).length === 0) return null;
  const holds = (row: TimelinePiece[]) =>
    shown?.layer === layer &&
    row.some(
      (p) =>
        p.name === shown.name &&
        p.start_ms < shown.end_ms &&
        p.end_ms > shown.start_ms,
    );
  return (
    <div className="tl-row-lane">
      <div className="tl-lane-name">{name}</div>
      {rows(pieces).map((row, at) => (
        <div
          key={at}
          className="tl-lane behind"
          data-layer={layer}
          data-row={at}
          aria-label={name}
        >
          <Bars bars={bars(row, span, color)} span={span} />
          <Picked shown={holds(row) ? shown : null} span={span} />
        </div>
      ))}
    </div>
  );
}

/** One strip for what was in front, and one below for each background layer. */
export function Strips(props: StripsProps) {
  const { pieces, categories, by, span, day } = props;
  const { shown, marked, lanes, main, ofLayer, color } = useStrips(props);
  // Where the future starts: after what is recorded, else as of opening.
  const [opened] = useState(() => Date.now());
  const now = Math.max(opened, ...pieces.map((p) => p.end_ms));
  return (
    <div className="tl-strips">
      <div
        {...lanes}
        className="tl-lanes"
        role="group"
        aria-label="Strips: arrow keys step through the bars, Enter opens one"
        tabIndex={0}
      >
        <div className="tl-row-lane">
          <div className="tl-lane-name">Main</div>
          <div className="tl-lane front">
            <Bars bars={main} span={span} marked={by === "category"} />
            {now < span.hi && (
              <span className="tl-future" style={place(now, day.hi, span)} />
            )}
            <MinuteGrid span={span} />
            <Picked
              shown={shown?.layer === "main" ? shown : null}
              span={span}
            />
            {marked && (
              <span
                className="strip-mark"
                style={place(marked.lo, marked.hi, span)}
              />
            )}
          </div>
        </div>
        {BACKGROUND.map(([layer, name]) => (
          <Behind
            key={layer}
            layer={layer}
            name={name}
            pieces={ofLayer(layer)}
            color={color}
            span={span}
            shown={shown}
          />
        ))}
      </div>
      {shown && <Tip shown={shown} span={span} />}
      <Axis span={span} day={day} />
      <Legend by={by} categories={categories} pieces={pieces} />
    </div>
  );
}
