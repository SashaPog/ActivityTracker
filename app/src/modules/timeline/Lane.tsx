import type { CSSProperties } from "react";
import type { Span } from "../../strip/span";
import type { Bar } from "./pieces";

/** Where `[from, to)` lies on a strip that shows `span`. */
export function place(from: number, to: number, span: Span): CSSProperties {
  const width = span.hi - span.lo;
  const left = Math.max(from, span.lo);
  return {
    left: `${String(((left - span.lo) / width) * 100)}%`,
    width: `${String(((Math.min(to, span.hi) - left) / width) * 100)}%`,
  };
}

/** The bars of a strip of one layer, so that no two start together. */
export function Bars(props: {
  bars: Bar[];
  span: Span;
  /** By category: passive is lighter and AFK hatched, or the state is lost. */
  marked?: boolean;
}) {
  const { bars, span, marked = false } = props;
  return bars.map((b) => (
    <i
      key={b.start_ms}
      // No state name here: `.active` and the like are the dashboard's
      // colors and would paint over `--bar`.
      className={marked ? `tl-bar tl-is-${b.state}` : "tl-bar"}
      style={
        {
          ...place(b.start_ms, b.end_ms, span),
          "--bar": b.color,
        } as CSSProperties
      }
    />
  ));
}
