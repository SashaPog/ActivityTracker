import type { WidgetId, Widgets } from "../../api";

/** One item checkbox of a widget, with the widgets it would store. */
export interface ItemToggle {
  key: string;
  label: string;
  on: boolean;
  set: (on: boolean) => Widgets;
}

const LABELS: { [W in WidgetId]: [keyof Widgets[W]["items"], string][] } = {
  pill: [
    ["app", "App"],
    ["session", "Session time"],
    ["afk", "AFK in session"],
  ],
  card: [
    ["state", "App and state"],
    ["session", "Session time"],
    ["bar", "Today's state bar"],
    ["today", "Today used / AFK"],
    ["app_today", "App today"],
  ],
  blocks: [
    ["app", "App and session"],
    ["browser", "Browser"],
    ["games", "Games"],
    ["apps", "Apps"],
    ["today", "Today used"],
  ],
};

/** The item checkboxes of widget `id` (SPEC §9.10). */
export function widgetItems(w: Widgets, id: WidgetId): ItemToggle[] {
  const items = w[id].items as unknown as Record<string, boolean>;
  return LABELS[id].map(([key, label]) => {
    const k = key as string;
    return {
      key: k,
      label,
      on: items[k] ?? false,
      set: (on: boolean) => ({
        ...w,
        [id]: { ...w[id], items: { ...items, [k]: on } },
      }),
    };
  });
}

/** `order` with `id` moved one place up (`-1`) or down (`1`). */
export function moveWidget(w: Widgets, id: WidgetId, by: -1 | 1): Widgets {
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
