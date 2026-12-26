import type { CSSProperties } from "react";
import type { Bar } from "./pieces";
import type { Span } from "./span";

/** Where `[from, to)` lies on a strip that shows `span`. */
export function place(from: number, to: number, span: Span): CSSProperties {
  const width = span.hi - span.lo;
  const left = Math.max(from, span.lo);
  return {
    left: `${String(((left - span.lo) / width) * 100)}%`,
    width: `${String(((Math.min(to, span.hi) - left) / width) * 100)}%`,
  };
}

/** The bars of a strip. */
export function Bars({
  bars,
  span,
  picked,
}: {
  bars: Bar[];
  span: Span;
  /** The start of the bar that is chosen. */
  picked?: number;
}) {
  return bars.map((b) => (
    <i
      key={b.start_ms}
      className={`tl-bar ${b.state}`}
      data-picked={b.start_ms === picked || undefined}
      style={
        {
          ...place(b.start_ms, b.end_ms, span),
          "--bar": b.color,
        } as CSSProperties
      }
    />
  ));
}
