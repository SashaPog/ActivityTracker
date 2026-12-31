import {
  useRef,
  useState,
  type KeyboardEvent,
  type MouseEvent,
  type RefObject,
} from "react";
import type { DayStrip, StripBar } from "../api";
import { STATE_LABELS, formatDuration } from "../format";
import {
  barAfterKey,
  hoverAt,
  tipAlign,
  tooltipBelow,
  type StripHover,
} from "./strip";
import { localTime } from "../clock";

/** Hovering within this many pixels of a bar shows that bar. */
const SNAP_PX = 8;

/** "Active 09:00–11:00 · 2 h 0 min" */
function describe(h: StripHover): string {
  const [label, start, end] =
    h.kind === "bar"
      ? [STATE_LABELS[h.bar.state], h.bar.start_ms, h.bar.end_ms]
      : ["No data", h.start_ms, h.end_ms];
  return `${label} ${localTime(start)}–${localTime(end)} · ${formatDuration(end - start)}`;
}

interface Tip {
  x: number;
  w: number;
  text: string;
  below: boolean;
}

/**
 * The tooltip of a strip, drawn by React outside the clipped strip: the exact
 * bar nearest the cursor, or the stretch with no data. `avoid` is an element
 * above the strip (the legend) it must not cover.
 */
export function useStripTooltip(
  strip: DayStrip,
  shown: readonly StripBar[],
  avoid: RefObject<HTMLElement | null> | undefined,
) {
  const tipEl = useRef<HTMLDivElement>(null);
  const [tip, setTip] = useState<Tip | null>(null);
  /** The bar the keyboard is on. */
  const cursor = useRef<StripBar | null>(null);

  /** Shows `h` at `x` px of the strip `box`. */
  const show = (box: DOMRect, x: number, h: StripHover) => {
    // Until the tooltip has been measured, assume one line of 12px text.
    const below = tooltipBelow(
      box.top,
      avoid?.current?.getBoundingClientRect().bottom,
      tipEl.current?.offsetHeight ?? 30,
    );
    setTip({ x, w: box.width, text: describe(h), below });
  };

  const onMove = (e: MouseEvent<HTMLDivElement>) => {
    const box = e.currentTarget.getBoundingClientRect();
    if (box.width <= 0) return;
    const x = e.clientX - box.left;
    const { from_ms, to_ms } = strip.range;
    const msPerPx = (to_ms - from_ms) / box.width;
    const h = hoverAt(strip, shown, {
      t: from_ms + x * msPerPx,
      snapMs: SNAP_PX * msPerPx,
      nowMs: Date.now(),
    });
    if (h) show(box, x, h);
    else setTip(null);
  };
  const hide = () => {
    cursor.current = null;
    setTip(null);
  };

  /** Left/Right/Home/End walk the exact bars; Escape hides the details. */
  const onKeyDown = (e: KeyboardEvent<HTMLDivElement>) => {
    if (e.key === "Escape") {
      hide();
      return;
    }
    const bar = barAfterKey(strip.bars, cursor.current, e.key);
    if (!bar) return;
    e.preventDefault();
    cursor.current = bar;
    const box = e.currentTarget.getBoundingClientRect();
    const { from_ms, to_ms } = strip.range;
    const mid = (bar.start_ms + bar.end_ms) / 2;
    show(box, ((mid - from_ms) / (to_ms - from_ms)) * box.width, {
      kind: "bar",
      bar,
    });
  };

  const align = tip ? tipAlign(tip.x, tip.w) : "middle";
  return { tip, tipEl, align, onMove, onLeave: hide, onKeyDown };
}
