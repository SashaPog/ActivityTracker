import { useState, type KeyboardEvent, type PointerEvent } from "react";
import type { Category, TimelinePiece } from "../../api";
import { Bars, place } from "./Lane";
import { Legend } from "./Legend";
import {
  bars,
  colorOf,
  stretchAt,
  wholeStretches,
  type Bar,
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
  ["bg_watch", "Background video"],
  ["bg_audio", "Background sound"],
] as const;

/** How close to a stretch the pointer still means it, as a part of the span. */
const SLACK = 1 / 300;

type Layer = TimelinePiece["layer"];

/** The lane the pointer is in. */
const layerAt = (target: EventTarget): Layer =>
  ((target as Element).closest("[data-layer]")?.getAttribute("data-layer") ??
    "main") as Layer;

function useStrips(props: StripsProps) {
  const { pieces, categories, by, span, day, onSpan, onPick } = props;
  const [shown, setShown] = useState<TimelinePiece | null>(null);
  const color = (p: TimelinePiece) => colorOf(p, by, categories);
  const ofLayer = (layer: Layer) => pieces.filter((p) => p.layer === layer);
  const at = (t: number, layer: Layer) =>
    stretchAt(wholeStretches(ofLayer(layer)), t, (span.hi - span.lo) * SLACK);
  const { ref, marked, handlers } = useGestures({
    span,
    day,
    onSpan,
    onPick: (t) => {
      const found = at(t, shown?.layer ?? "main");
      if (found) onPick(found);
    },
  });
  const hover = (e: PointerEvent<HTMLDivElement>) => {
    handlers.onPointerMove(e);
    const box = e.currentTarget.getBoundingClientRect();
    const part = (e.clientX - box.left) / box.width;
    const t = span.lo + part * (span.hi - span.lo);
    setShown(at(t, layerAt(e.target)) ?? null);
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

/** A thin lane of what ran behind, under its name. */
function Behind(props: {
  layer: Layer;
  name: string;
  found: Bar[];
  span: Span;
  shown: TimelinePiece | null;
}) {
  const { layer, name, found, span, shown } = props;
  if (found.length === 0) return null;
  return (
    <div className="tl-row-lane">
      <div className="tl-lane-name">{name}</div>
      <div className="tl-lane behind" data-layer={layer} aria-label={name}>
        <Bars bars={found} span={span} />
        <Picked shown={shown?.layer === layer ? shown : null} span={span} />
      </div>
    </div>
  );
}

/** One strip for what was in front, and one below for each background layer. */
export function Strips(props: StripsProps) {
  const { pieces, categories, by, span, day } = props;
  const { shown, marked, lanes, main, ofLayer, color } = useStrips(props);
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
            found={bars(ofLayer(layer), span, color)}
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
