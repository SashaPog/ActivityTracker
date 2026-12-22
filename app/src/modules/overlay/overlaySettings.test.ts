import { describe, expect, it } from "vitest";
import type { Widgets } from "../../api";
import { clampKeep, moveWidget, widgetItems } from "./overlaySettings";

const corner = { type: "corner", corner: "top_right" } as const;

function widgets(): Widgets {
  return {
    order: ["pill", "card", "blocks"],
    pill: {
      on: false,
      items: { app: true, session: true, afk: true },
      position: corner,
    },
    card: {
      on: true,
      items: {
        state: true,
        session: true,
        bar: true,
        today: true,
        app_today: true,
      },
      position: corner,
    },
    blocks: {
      on: false,
      items: { app: true, browser: true, games: true, apps: true, today: true },
      position: corner,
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
    const items = widgetItems(w, "card");
    expect(items.map((t) => t.key)).toEqual([
      "state",
      "session",
      "bar",
      "today",
      "app_today",
    ]);
    const next = items[4].set(false);
    expect(next.card.items.app_today).toBe(false);
    expect(next.card.items.bar).toBe(true);
    expect(next.pill).toBe(w.pill);
    expect(widgetItems(w, "pill").map((t) => t.label)).toEqual([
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
