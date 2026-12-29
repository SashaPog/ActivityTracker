import { describe, expect, it } from "vitest";
import type { CategoryEntry } from "../../api";
import { atLevel } from "./productivity";

const entry = (name: string, level_ms: number[]): CategoryEntry => ({
  kind: "app",
  category: null,
  name,
  value: name,
  ms: level_ms.reduce((a, b) => a + b, 0),
  level_ms,
  game: false,
  rules: [],
  pages: [],
});

describe("atLevel", () => {
  it("takes those with time at the level, by that time and not the whole", () => {
    const rows = atLevel(
      [entry("a", [5, 0, 90, 0, 0]), entry("b", [10, 0, 0, 0, 0])],
      0,
    );
    expect(rows.map((r) => [r.entry.name, r.ms])).toEqual([
      ["b", 10],
      ["a", 5],
    ]);
    expect(atLevel([entry("a", [5, 0, 0, 0, 0])], 4)).toEqual([]);
  });
});
