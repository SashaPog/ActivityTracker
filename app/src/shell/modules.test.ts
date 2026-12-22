import { describe, expect, it } from "vitest";
import type { ModuleInfo } from "../api";
import type { ShownStats } from "../dashboard/live";
import type { Manifest } from "./manifest";
import {
  dashboardCards,
  isOn,
  navEntries,
  settingsCards,
  settingsPages,
} from "./modules";

const Nothing = () => null;
const row = (key: string, in_effect: boolean): ModuleInfo => ({
  key,
  name: key,
  chosen: in_effect,
  in_effect,
  blocked_by: null,
});
const stats = (usedMs: number) =>
  ({ blocks: { browser: { used_ms: usedMs } } }) as unknown as ShownStats;

const core: Manifest = {
  nav: [
    { screen: "settings", label: "S", icon: null, order: 20, ready: true },
    { screen: "dashboard", label: "D", icon: null, order: 10, ready: true },
  ],
  settingsPages: [
    { id: "modules", label: "M", order: 20, show: (n) => n > 0 },
    { id: "general", label: "G", order: 10 },
  ],
  cards: [{ id: "apps", area: "blocks", order: 30, Card: Nothing }],
};
const browser: Manifest = {
  module: "browser",
  nav: [{ screen: "reports", label: "R", icon: null, order: 15, ready: true }],
  settingsCards: [{ id: "ext", page: "tracking", order: 1, Card: Nothing }],
  cards: [
    {
      id: "browser",
      area: "blocks",
      order: 10,
      Card: Nothing,
      hasData: (s) => s.blocks.browser.used_ms > 0,
    },
  ],
};
const all = [core, browser];

describe("isOn", () => {
  it("is on without a key, without rows and for a module with no switch", () => {
    expect(isOn([], "browser")).toBe(true);
    expect(isOn([row("video", false)], undefined)).toBe(true);
    expect(isOn([row("video", false)], "overlay")).toBe(true);
  });

  it("follows what runs, not what was chosen", () => {
    expect(isOn([row("browser", true)], "browser")).toBe(true);
    expect(isOn([row("browser", false)], "browser")).toBe(false);
  });
});

describe("what the manifests bring", () => {
  const on = [row("browser", true)];
  const off = [row("browser", false)];

  it("puts nav entries in order, and drops those of a module that is off", () => {
    expect(navEntries(all, on).map((n) => n.label)).toEqual(["D", "R", "S"]);
    expect(navEntries(all, off).map((n) => n.label)).toEqual(["D", "S"]);
  });

  it("lists a page only when it asks to be shown", () => {
    expect(settingsPages(all, []).map((p) => p.id)).toEqual(["general"]);
    expect(settingsPages(all, on).map((p) => p.id)).toEqual([
      "general",
      "modules",
    ]);
  });

  it("gives the cards of a page, and none of a module that is off", () => {
    expect(settingsCards(all, on, "tracking")).toHaveLength(1);
    expect(settingsCards(all, off, "tracking")).toHaveLength(0);
    expect(settingsCards(all, on, "other")).toHaveLength(0);
  });

  it("shows the cards of a module that runs", () => {
    const ids = dashboardCards(all, on, stats(0), "blocks").map((c) => c.id);
    expect(ids).toEqual(["browser", "apps"]);
  });

  it("hides the card of a module that is off, unless the range holds its time", () => {
    const empty = dashboardCards(all, off, stats(0), "blocks");
    expect(empty.map((c) => c.id)).toEqual(["apps"]);
    const old = dashboardCards(all, off, stats(5000), "blocks");
    expect(old.map((c) => c.id)).toEqual(["browser", "apps"]);
  });

  it("asks only for the cards of the area", () => {
    expect(dashboardCards(all, on, stats(0), "summary")).toEqual([]);
  });
});
