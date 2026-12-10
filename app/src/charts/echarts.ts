/**
 * ECharts, tree-shaken via `echarts/core` (SPEC stack table): only the parts the app draws with are
 * registered here. Charts import `echarts` from this module.
 */
import * as echarts from "echarts/core";
import { CustomChart } from "echarts/charts";
import { CanvasRenderer } from "echarts/renderers";

// No ECharts tooltips: they render inside the chart element, which clips
// them (task 3.5.2); charts draw their own tooltips in React.
echarts.use([CustomChart, CanvasRenderer]);

export { echarts };

/**
 * The value of a design token (`--name` in styles/tokens.css), for chart
 * options that take colors or fonts rather than CSS.
 */
export function token(name: `--${string}`): string {
  return getComputedStyle(document.documentElement)
    .getPropertyValue(name)
    .trim();
}
