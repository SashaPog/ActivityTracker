import { useEffect, useRef, type RefObject } from "react";
import type { CustomSeriesRenderItem, EChartsType } from "echarts";
import type { DayStrip, StripBar, StripState } from "../api";
import { echarts, token } from "../charts/echarts";
import { useShownTheme } from "../shell/theme";
import {
  chartRects,
  PENDING_STATE,
  STRIP_STATES,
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

/** The colour of each state, from the tokens. */
function stateColors(): Record<StripState, string> {
  return Object.fromEntries(
    [...STRIP_STATES, PENDING_STATE].map(({ state }) => [
      state,
      token(STATE_TOKENS[state]),
    ]),
  ) as Record<StripState, string>;
}

/** The chart's option: one custom series that draws a rect per bar. */
function chartOption(strip: DayStrip, shown: readonly StripBar[]) {
  const { rects, futureIndex } = chartRects(strip, shown, Date.now());
  const colors = stateColors();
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
  return {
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
  };
}

/**
 * Draws `shown` (the smoothed bars of `strip`) in the element the returned
 * ref is put on: one chart per element, resized with it, disposed with it.
 */
export function useStripChart(
  strip: DayStrip,
  shown: readonly StripBar[],
): RefObject<HTMLDivElement | null> {
  const el = useRef<HTMLDivElement>(null);
  const chart = useRef<EChartsType | null>(null);
  const theme = useShownTheme();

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
    chart.current?.setOption(chartOption(strip, shown), { notMerge: true });
    // The colors are read from the tokens: again when the theme changes.
  }, [strip, shown, theme]);

  return el;
}
