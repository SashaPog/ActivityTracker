import { place } from "../../strip/Marks";
import type { CSSProperties } from "react";
import type { Span } from "../../strip/span";
import type { Bar } from "./pieces";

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
