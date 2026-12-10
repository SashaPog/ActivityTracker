import {
  useEffect,
  useMemo,
  useRef,
  useState,
  type MouseEvent,
  type RefObject,
} from "react";
import type { CustomSeriesRenderItem, EChartsType } from "echarts";
import type { DayStrip as DayStripData, StripState } from "../api";
import { echarts, token } from "../charts/echarts";
import { formatDuration } from "../format";
import {
  hoverAt,
  PENDING_STATE,
  localTime,
  smoothBars,
  STRIP_STATES,
  stripRects,
  tooltipBelow,
  type StripHover,
  type StripRect,
} from "./strip";

const STATE_TOKENS: Record<StripState, `--${string}`> = {
  active: "--state-active",
  passive: "--state-passive",
  afk: "--state-afk",
  away: "--state-away",
  desktop: "--state-desktop",
  pending: "--state-pending",
};

const STATE_LABELS = Object.fromEntries(
  [...STRIP_STATES, PENDING_STATE].map((s) => [s.state, s.label]),
) as Record<StripState, string>;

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

/**
 * One day as a strip of bars colored by state (ECharts custom series).
 * The bars are smoothed for display; the tooltip, drawn by React outside
 * the clipped strip, shows the exact bar nearest the cursor. Time with no
 * data shows the hatched track (`.day-strip`); the rest of today after now
 * is plain track.
 */
export function DayStrip({
  strip,
  label,
  mini = false,
  avoid,
}: {
  strip: DayStripData;
  /** Accessible name, e.g. "Mon 7". */
  label: string;
  /** A thin strip, as in the week view. */
  mini?: boolean;
  /** An element above the strip the tooltip must not cover (the legend). */
  avoid?: RefObject<HTMLElement | null>;
}) {
  const el = useRef<HTMLDivElement>(null);
  const chart = useRef<EChartsType | null>(null);
  const shown = useMemo(() => smoothBars(strip.bars), [strip]);
  const tipEl = useRef<HTMLDivElement>(null);
  const [tip, setTip] = useState<{
    x: number;
    w: number;
    text: string;
    below: boolean;
  } | null>(null);

  // One chart per element; resized with it, disposed with it.
  useEffect(() => {
    const div = el.current;
    if (!div) return;
    const c = echarts.init(div, undefined, { renderer: "canvas" });
    chart.current = c;
    const observer = new ResizeObserver(() => {
      c.resize();
    });
    observer.observe(div);
    return () => {
      observer.disconnect();
      c.dispose();
      chart.current = null;
    };
  }, []);

  useEffect(() => {
    const c = chart.current;
    if (!c) return;
    const { from_ms, to_ms } = strip.range;
    const now = Date.now();
    const rects = stripRects({ ...strip, bars: shown });
    // The future of today is not "no data": cover the hatch with plain track.
    if (now < to_ms) {
      const start = Math.max(now, from_ms);
      rects.push({
        x0: (start - from_ms) / (to_ms - from_ms),
        x1: 1,
        state: "active", // unused: drawn with `future`
        start_ms: start,
        end_ms: to_ms,
      });
    }
    const futureIndex = now < to_ms ? rects.length - 1 : -1;
    const colors = Object.fromEntries(
      [...STRIP_STATES, PENDING_STATE].map(({ state }) => [
        state,
        token(STATE_TOKENS[state]),
      ]),
    ) as Record<StripState, string>;
    const track = token("--track");
    const renderItem: CustomSeriesRenderItem = (params, api) => {
      const r = rects[params.dataIndex] as StripRect | undefined;
      if (!r) return null;
      const w = api.getWidth();
      const x = r.x0 * w;
      return {
        type: "rect",
        silent: true,
        // At least 1px, so a short bar on its own stays visible.
        shape: {
          x,
          y: 0,
          width: Math.max(1, r.x1 * w - x),
          height: api.getHeight(),
        },
        style: {
          fill: params.dataIndex === futureIndex ? track : colors[r.state],
        },
      };
    };
    c.setOption(
      {
        animation: false,
        series: [
          {
            type: "custom",
            coordinateSystem: "none",
            silent: true,
            renderItem,
            data: rects.map((r) => [r.x0, r.x1]),
          },
        ],
      },
      { notMerge: true },
    );
  }, [strip, shown]);

  const onMove = (e: MouseEvent<HTMLDivElement>) => {
    const box = e.currentTarget.getBoundingClientRect();
    if (box.width <= 0) return;
    const x = e.clientX - box.left;
    const { from_ms, to_ms } = strip.range;
    const msPerPx = (to_ms - from_ms) / box.width;
    const t = from_ms + x * msPerPx;
    const h = hoverAt(strip, shown, t, SNAP_PX * msPerPx, Date.now());
    // Until the tooltip has been measured, assume one line of 12px text.
    const below = tooltipBelow(
      box.top,
      avoid?.current?.getBoundingClientRect().bottom,
      tipEl.current?.offsetHeight ?? 30,
    );
    setTip(h ? { x, w: box.width, text: describe(h), below } : null);
  };

  const align = tip
    ? tip.x < tip.w * 0.15
      ? "start"
      : tip.x > tip.w * 0.85
        ? "end"
        : "middle"
    : "middle";

  return (
    <div
      className="strip-wrap"
      onMouseMove={onMove}
      onMouseLeave={() => {
        setTip(null);
      }}
    >
      <div
        ref={el}
        className={mini ? "day-strip mini" : "day-strip"}
        role="img"
        aria-label={`${label}: ${rectsSummary(strip)}`}
      />
      {tip && (
        <div
          ref={tipEl}
          className={`strip-tooltip ${align}${tip.below ? " below" : ""}`}
          role="tooltip"
          style={{ left: `${String(tip.x)}px` }}
        >
          {tip.text}
        </div>
      )}
    </div>
  );
}

/** Screen-reader text: total time per state on the strip (exact bars). */
function rectsSummary(strip: DayStripData): string {
  const totals = new Map<StripState, number>();
  for (const r of stripRects(strip)) {
    totals.set(r.state, (totals.get(r.state) ?? 0) + r.end_ms - r.start_ms);
  }
  if (totals.size === 0) return "no data";
  return STRIP_STATES.filter((s) => totals.has(s.state))
    .map((s) => `${s.label} ${formatDuration(totals.get(s.state) ?? 0)}`)
    .join(", ");
}
