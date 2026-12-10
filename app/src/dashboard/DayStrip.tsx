import { useEffect, useRef } from "react";
import type { CustomSeriesRenderItem, EChartsType } from "echarts";
import type { DayStrip as DayStripData, StripState } from "../api";
import { echarts, token } from "../charts/echarts";
import { formatDuration } from "../format";
import { localTime, STRIP_STATES, stripRects, type StripRect } from "./strip";

const STATE_TOKENS: Record<StripState, `--${string}`> = {
  active: "--state-active",
  passive: "--state-passive",
  afk: "--state-afk",
  away: "--state-away",
  desktop: "--state-desktop",
};

const STATE_LABELS = Object.fromEntries(
  STRIP_STATES.map((s) => [s.state, s.label]),
) as Record<StripState, string>;

/** "Active 09:00–11:00 · 2 h 0 min" for the tooltip. */
function describe(r: StripRect): string {
  return `${STATE_LABELS[r.state]} ${localTime(r.start_ms)}–${localTime(r.end_ms)} · ${formatDuration(r.end_ms - r.start_ms)}`;
}

/**
 * One day as a strip of bars colored by state (ECharts custom series). The
 * track behind it and its size come from CSS (`.day-strip`).
 */
export function DayStrip({
  strip,
  label,
  mini = false,
}: {
  strip: DayStripData;
  /** Accessible name, e.g. "Mon 7". */
  label: string;
  /** A thin strip, as in the week view. */
  mini?: boolean;
}) {
  const el = useRef<HTMLDivElement>(null);
  const chart = useRef<EChartsType | null>(null);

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
    const rects = stripRects(strip);
    const colors = Object.fromEntries(
      STRIP_STATES.map(({ state }) => [state, token(STATE_TOKENS[state])]),
    ) as Record<StripState, string>;
    const renderItem: CustomSeriesRenderItem = (params, api) => {
      const r = rects[params.dataIndex] as StripRect | undefined;
      if (!r) return null;
      const w = api.getWidth();
      const x = r.x0 * w;
      return {
        type: "rect",
        // At least 1px, so short AFK or away stretches stay visible.
        shape: {
          x,
          y: 0,
          width: Math.max(1, r.x1 * w - x),
          height: api.getHeight(),
        },
        style: { fill: colors[r.state] },
      };
    };
    c.setOption(
      {
        animation: false,
        tooltip: {
          trigger: "item",
          backgroundColor: token("--raised"),
          borderColor: token("--border"),
          textStyle: {
            color: token("--text"),
            fontFamily: token("--font-body"),
            fontSize: 12,
          },
          formatter: (p: unknown) => {
            const i = (p as { dataIndex?: number }).dataIndex;
            const r =
              i === undefined ? undefined : (rects[i] as StripRect | undefined);
            return r ? describe(r) : "";
          },
        },
        series: [
          {
            type: "custom",
            coordinateSystem: "none",
            renderItem,
            data: rects.map((r) => [r.x0, r.x1]),
          },
        ],
      },
      { notMerge: true },
    );
  }, [strip]);

  return (
    <div
      ref={el}
      className={mini ? "day-strip mini" : "day-strip"}
      role="img"
      aria-label={`${label}: ${rectsSummary(strip)}`}
    />
  );
}

/** Screen-reader text: total time per state on the strip. */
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
