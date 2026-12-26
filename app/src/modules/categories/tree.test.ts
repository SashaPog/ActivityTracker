import { describe, expect, it } from "vitest";
import type { Category } from "../../api";
import { canMove, categoryPath, family, placed } from "./tree";

const cat = (id: number, parent: number | null, name: string): Category => ({
  id,
  parent,
  name,
  color: "",
  productivity: 2,
});
const all = [
  cat(1, null, "Work"),
  cat(6, null, "Fun"),
  cat(2, 1, "Programming"),
  cat(3, 2, "Side project"),
];

describe("category tree", () => {
  it("puts each category above its children", () => {
    expect(placed(all).map((p) => [p.category.id, p.depth])).toEqual([
      [1, 0],
      [2, 1],
      [3, 2],
      [6, 0],
    ]);
    expect(family(all, 1)).toEqual([1, 2, 3]);
    expect(categoryPath(all, 3)).toBe("Work › Programming › Side project");
  });

  it("moves a category only outside itself, and only somewhere new", () => {
    expect(canMove(all, 2, 6)).toBe(true);
    expect(canMove(all, 2, null)).toBe(true);
    expect(canMove(all, 1, 3)).toBe(false);
    expect(canMove(all, 1, 1)).toBe(false);
    expect(canMove(all, 2, 1)).toBe(false);
  });
});
