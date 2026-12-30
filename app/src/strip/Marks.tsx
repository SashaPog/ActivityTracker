import type { CSSProperties } from "react";
import type { TimelinePiece } from "../api";
import type { Span } from "./span";
import { PieceHead, PieceState } from "./PieceHead";
import { pieceLength, pieceSpan } from "./text";
import "./marks.css";

/** Where `[from, to)` lies on a strip that shows `span`. */
export function place(from: number, to: number, span: Span): CSSProperties {
  const width = span.hi - span.lo;
  const left = Math.max(from, span.lo);
  return {
    left: `${String(((left - span.lo) / width) * 100)}%`,
    width: `${String(((Math.min(to, span.hi) - left) / width) * 100)}%`,
  };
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
      <PieceHead piece={shown} />
      {shown.url && <div className="piece-url">{shown.url}</div>}
      <div className="piece-foot">
        <PieceState piece={shown} />
        <span>{pieceSpan(shown)}</span>
        <strong>{pieceLength(shown)}</strong>
      </div>
    </div>
  );
}
