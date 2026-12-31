import { useState, type KeyboardEvent, type PointerEvent } from "react";
import type { TimelinePiece } from "../api";
import { panTo, type Span } from "../strip/span";
import {
  asOfNow,
  SLACK,
  stepped,
  stretchAt,
  wholeStretches,
} from "../strip/stretches";

/**
 * The whole stretch the pointer or the arrows are on, as on the Timeline:
 * Enter or a click opens it.
 */
export function useStretches(
  pieces: TimelinePiece[],
  span: Span,
  day: Span,
  on: {
    onSpan: (span: Span) => void;
    onPick: (piece: TimelinePiece) => void;
  },
) {
  const [pointed, setShown] = useState<TimelinePiece | null>(null);
  const main = wholeStretches(pieces.filter((p) => p.layer === "main"));
  const shown = asOfNow(main, pointed);
  const at = (t: number) =>
    stretchAt(main, t, (span.hi - span.lo) * SLACK) ?? null;
  const onKey = (e: KeyboardEvent) => {
    const step = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
    if (main.length === 0) return;
    if (step !== undefined) {
      const next = stepped(main, shown, step);
      // The view follows a step that leaves it.
      if (next && (next.end_ms <= span.lo || next.start_ms >= span.hi))
        on.onSpan(panTo(span, day, next.start_ms));
      setShown(next);
    } else if (e.key === "Enter" && shown) on.onPick(shown);
    else return;
    e.preventDefault();
    e.stopPropagation();
  };
  return {
    shown,
    onKey,
    hover: (e: PointerEvent<HTMLDivElement>) => {
      const box = e.currentTarget.getBoundingClientRect();
      if (box.width <= 0) return;
      const part = (e.clientX - box.left) / box.width;
      setShown(at(span.lo + part * (span.hi - span.lo)));
    },
    leave: () => {
      setShown(null);
    },
    pick: (t: number) => {
      const found = shown ?? at(t);
      if (found) on.onPick(found);
    },
  };
}
