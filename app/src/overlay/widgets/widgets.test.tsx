// @vitest-environment jsdom
import { cleanup, render } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import type { WidgetPayload } from "../../api";
import { Card } from "./Card";
import { Categories } from "./Categories";
import { Pill } from "./Pill";

afterEach(cleanup);

const empty: WidgetPayload = {
  id: "card",
  on: [],
  height: 0,
  label: null,
  site: null,
  state: null,
  session_ms: null,
  session_afk_ms: null,
  bar: null,
  used_ms: null,
  afk_ms: null,
  app_line: null,
  browser_ms: null,
  games_ms: null,
  apps_ms: null,
  categories: null,
};

const chrome: WidgetPayload = {
  ...empty,
  label: { type: "app", name: "Google Chrome" },
  site: "youtube.com",
  state: "passive",
  session_ms: 725_000,
  session_afk_ms: 60_000,
};

const text = (node: React.ReactElement) => render(node).container.textContent;

describe("overlay widgets", () => {
  it("names a widget that has nothing to show", () => {
    expect(text(<Pill w={empty} />)).toBe("Mini pill");
    cleanup();
    expect(text(<Card w={empty} />)).toBe("Card");
  });

  it("shows the site instead of the browser in the pill", () => {
    const shown = text(<Pill w={chrome} />);
    expect(shown).toContain("youtube.com");
    expect(shown).not.toContain("Chrome");
    expect(shown).toContain("12:05");
    expect(shown).toContain("AFK");
  });

  it("shows both in the card, with today's total and the state bar", () => {
    const view = render(
      <Card
        w={{
          ...chrome,
          used_ms: 3_600_000,
          bar: { active_ms: 3, passive_ms: 1, afk_ms: 0, pending_ms: 0 },
        }}
      />,
    );
    expect(view.container.textContent).toContain("Chrome · ");
    expect(view.container.textContent).toMatch(/At the PC today\s·\s1\sh/);
    expect(view.container.querySelectorAll(".ov-bar > div")).toHaveLength(2);
  });
});

describe("widget D", () => {
  it("lists the categories with their shares", () => {
    const shown = text(
      <Categories
        w={{
          ...empty,
          id: "categories",
          categories: [
            { name: "Work", color: "#4c8dff", ms: 3_600_000, share: 75 },
            { name: "Private time", color: null, ms: 1_200_000, share: 25 },
          ],
        }}
      />,
    );
    expect(shown).toContain("Work75 %");
    expect(shown).toContain("Private time25 %");
  });

  it("names itself on an empty day", () => {
    expect(text(<Categories w={{ ...empty, categories: [] }} />)).toBe(
      "Categories",
    );
  });
});
