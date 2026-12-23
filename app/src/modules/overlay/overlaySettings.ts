import type { Widget, WidgetInfo, Widgets } from "../../api";

/** One item checkbox of a widget, with the widgets it would store. */
export interface ItemToggle {
  key: string;
  label: string;
  on: boolean;
  set: (on: boolean) => Widgets;
}

/** `w` with the fields `change` of widget `id` replaced. */
export function withWidget(
  w: Widgets,
  id: string,
  change: Partial<Widget>,
): Widgets {
  const widget = w.widgets[id];
  return { ...w, widgets: { ...w.widgets, [id]: { ...widget, ...change } } };
}

/** The item checkboxes of widget `info` (SPEC §9.10): its items come from
 * the widget table in Rust. */
export function widgetItems(w: Widgets, info: WidgetInfo): ItemToggle[] {
  const widget = w.widgets[info.id];
  const items = widget.items;
  return info.items.map(({ key, label }) => ({
    key,
    label,
    on: items[key] ?? true,
    set: (on: boolean) =>
      withWidget(w, info.id, { items: { ...items, [key]: on } }),
  }));
}

/** `order` with `id` moved one place up (`-1`) or down (`1`). */
export function moveWidget(w: Widgets, id: string, by: -1 | 1): Widgets {
  const order = [...w.order];
  const i = order.indexOf(id);
  const j = i + by;
  if (i < 0 || j < 0 || j >= order.length) return w;
  const other = order[j];
  order[j] = id;
  order[i] = other;
  return { ...w, order };
}

/** A valid "Keep for N min" value (1–30, whole minutes), or `null`. */
export function clampKeep(n: number): number | null {
  if (!Number.isFinite(n)) return null;
  return Math.min(30, Math.max(1, Math.round(n)));
}
