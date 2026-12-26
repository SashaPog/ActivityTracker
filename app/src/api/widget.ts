import { call } from "./error";
import type { WidgetToday } from "./generated";

/** Today, for the tray widget. */
export function widgetToday(): Promise<WidgetToday> {
  return call("widget_today");
}

/** Closes the widget; `dashboard`: and opens the dashboard. */
export function widgetClose(dashboard: boolean): Promise<void> {
  return call("widget_close", { dashboard });
}
