import { describe, expect, it } from "vitest";
import type { ModuleInfo } from "../api";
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

const core: Manifest = {
  nav: [
    { screen: "settings", label: "S", icon: null, order: 20, ready: true },
    { screen: "dashboard", label: "D", icon: null, order: 10, ready: true },
  ],
  settingsPages: [
    { id: "modules", label: "M", order: 20, show: (n) => n > 0 },
    { id: "general", label: "G", order: 10 },
  ],
  cards: [
    { id: "apps", title: "apps", area: "blocks", order: 30, Card: Nothing },
  ],
};
const browser: Manifest = {
  module: "browser",
  nav: [{ screen: "reports", label: "R", icon: null, order: 15, ready: true }],
  settingsCards: [{ id: "ext", page: "tracking", order: 1, Card: Nothing }],
  cards: [
    {
      id: "browser",
      title: "browser",
      area: "blocks",
      order: 10,
      Card: Nothing,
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

  it("gives the cards in order, each told whether its module is off", () => {
    expect(dashboardCards(all, on, "blocks").map((c) => [c.id, c.off])).toEqual(
      [
        ["browser", false],
        ["apps", false],
      ],
    );
    expect(
      dashboardCards(all, off, "blocks").map((c) => [c.id, c.off]),
    ).toEqual([
      ["browser", true],
      ["apps", false],
    ]);
  });

  it("asks only for the cards of the area", () => {
    expect(dashboardCards(all, on, "summary")).toEqual([]);
  });
});
