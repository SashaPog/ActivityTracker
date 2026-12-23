import { describe, expect, it } from "vitest";
import type { WidgetInfo, Widgets } from "../../api";
import { clampKeep, moveWidget, widgetItems } from "./overlaySettings";

const corner = { type: "corner", corner: "top_right" } as const;

/** What the widget table sends (SPEC §9.10). */
const INFO: WidgetInfo[] = [
  {
    id: "pill",
    name: "A · Mini pill",
    hint: "",
    available: true,
    items: [
      { key: "app", label: "App" },
      { key: "session", label: "Session time" },
      { key: "afk", label: "AFK in session" },
    ],
  },
  {
    id: "card",
    name: "B · Card",
    hint: "",
    available: true,
    items: [
      { key: "state", label: "App and state" },
      { key: "session", label: "Session time" },
      { key: "bar", label: "Today's state bar" },
      { key: "today", label: "Today used / AFK" },
      { key: "app_today", label: "App today" },
    ],
  },
];

function widgets(): Widgets {
  const widget = (on: boolean, keys: string[]) => ({
    on,
    items: Object.fromEntries(keys.map((k) => [k, true])),
    position: corner,
  });
  return {
    order: ["pill", "card", "blocks"],
    widgets: {
      pill: widget(false, ["app", "session", "afk"]),
      card: widget(true, ["state", "session", "bar", "today", "app_today"]),
      blocks: widget(false, ["app"]),
    },
  };
}

describe("moveWidget", () => {
  it("swaps with the neighbour and stops at the ends", () => {
    const w = widgets();
    expect(moveWidget(w, "card", -1).order).toEqual(["card", "pill", "blocks"]);
    expect(moveWidget(w, "card", 1).order).toEqual(["pill", "blocks", "card"]);
    expect(moveWidget(w, "pill", -1)).toBe(w);
    expect(moveWidget(w, "blocks", 1)).toBe(w);
  });
});

describe("widgetItems", () => {
  it("lists a widget's items and turns one off without touching the rest", () => {
    const w = widgets();
    const items = widgetItems(w, INFO[1]);
    expect(items.map((t) => t.key)).toEqual([
      "state",
      "session",
      "bar",
      "today",
      "app_today",
    ]);
    const next = items[4].set(false);
    expect(next.widgets.card.items.app_today).toBe(false);
    expect(next.widgets.card.items.bar).toBe(true);
    expect(next.widgets.pill).toBe(w.widgets.pill);
    expect(widgetItems(w, INFO[0]).map((t) => t.label)).toEqual([
      "App",
      "Session time",
      "AFK in session",
    ]);
  });
});

describe("clampKeep", () => {
  it("keeps 1–30 whole minutes", () => {
    expect(clampKeep(5)).toBe(5);
    expect(clampKeep(0)).toBe(1);
    expect(clampKeep(45)).toBe(30);
    expect(clampKeep(2.6)).toBe(3);
    expect(clampKeep(Number.NaN)).toBeNull();
  });
});
