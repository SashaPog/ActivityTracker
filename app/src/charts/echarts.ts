/**
 * ECharts, tree-shaken via `echarts/core` (SPEC stack table): only the parts the app draws with are
 * registered here. Charts import `echarts` from this module.
 */
import * as echarts from "echarts/core";
import { CustomChart } from "echarts/charts";
import { TooltipComponent } from "echarts/components";
import { CanvasRenderer } from "echarts/renderers";

echarts.use([CustomChart, TooltipComponent, CanvasRenderer]);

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
