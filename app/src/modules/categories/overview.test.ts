import { describe, expect, it } from "vitest";
import type {
  CategoriesOverview,
  CategoriesPage,
  CategoryEntry,
} from "../../api";
import {
  cards,
  groups,
  kindCounts,
  kindOf,
  moveDraft,
  topNames,
} from "./overview";

const cat = (id: number, parent: number | null, name: string) => ({
  id,
  parent,
  name,
  color: "",
  productivity: 2,
});
const page = {
  categories: [cat(1, null, "Work"), cat(2, 1, "Programming")],
  rules: [
    {
      id: 5,
      rank: 0,
      match_type: "app",
      pattern: "code.exe",
      title_contains: null,
      category: 2,
      productivity: null,
      enabled: true,
    },
  ],
} as CategoriesPage;

const entry = (
  name: string,
  category: number | null,
  ms: number,
): CategoryEntry => ({
  kind: "app",
  category,
  name,
  value: `${name}.exe`,
  ms,
  game: false,
  rules: [],
  level_ms: [0, 0, 0, 0, 0],
  pages: [],
});
const overview = {
  categories: [
    { id: 1, total_ms: 90, own_ms: 30 },
    { id: 2, total_ms: 60, own_ms: 60 },
  ],
  uncategorized_ms: 10,
  private_ms: 0,
  entries: [entry("a", 2, 60), entry("b", 1, 30), entry("c", null, 10)],
} as CategoriesOverview;

describe("categories overview", () => {
  it("has a card per top category, and for what has none", () => {
    expect(cards(page, overview).map((c) => [c.name, c.ms])).toEqual([
      ["Work", 90],
      ["Uncategorized", 10],
    ]);
  });

  it("groups what a card holds, adding up to its time", () => {
    const found = groups(page, overview, 1);
    expect(found.map((g) => g.name)).toEqual(["Work", "Programming"]);
    const ms = found.flatMap((g) => g.entries).reduce((s, e) => s + e.ms, 0);
    expect(ms).toBe(90);
    expect(topNames(found, 1)).toEqual(["a"]);
  });

  it("lists every sub-category, one without time too", () => {
    const idle = { ...overview, entries: [entry("b", 1, 30)] };
    expect(
      groups(page, idle, 1).map((g) => [g.name, g.entries.length]),
    ).toEqual([
      ["Work", 1],
      ["Programming", 0],
    ]);
  });

  it("counts what a group holds by kind, games apart", () => {
    const app = entry("c", null, 10);
    const game = { ...entry("g", null, 5), game: true };
    expect(kindOf(game)).toBe("game");
    expect(kindCounts([app, game, { ...game, value: "h" }])).toBe(
      "1 app · 2 games",
    );
  });

  it("moves by the entry's own rule where it has one", () => {
    const code = { match_type: "app", pattern: "Code.exe" } as const;
    expect(moveDraft(page, code, 1).id).toBe(5);
    const other = { match_type: "app", pattern: "b.exe" } as const;
    expect(moveDraft(page, other, 1)).toMatchObject({ id: null, category: 1 });
  });
});
