import { describe, expect, it } from "vitest";
import { arranged, moved, sectionsOf } from "./arrange";

const items = (...ids: string[]) => ids.map((id) => ({ id }));
const ids = (list: { id: string }[]) => list.map((x) => x.id).join(" ");

describe("arranged", () => {
  it("keeps the usual order without one of the user's", () => {
    expect(ids(arranged(items("a", "b", "c"), []))).toBe("a b c");
  });

  it("follows the user, and a card it does not name keeps its place", () => {
    expect(ids(arranged(items("a", "b", "c"), ["c", "a"]))).toBe("c b a");
    expect(ids(arranged(items("a", "b"), ["gone", "b", "a"]))).toBe("b a");
  });

  it("has an order of its own for the blocks of Ledger", () => {
    const blocks = items("browser", "games", "apps");
    expect(ids(arranged(blocks, [], "blocks"))).toBe("browser apps games");
    const order = ["games", "browser", "apps"];
    expect(ids(arranged(blocks, order, "blocks"))).toBe("games browser apps");
  });
});

describe("moved", () => {
  const shown = items("a", "b", "c");
  it("swaps with the neighbour", () => {
    expect(moved([], shown, "b", -1)).toEqual(["b", "a", "c"]);
    expect(moved([], shown, "b", 1)).toEqual(["a", "c", "b"]);
  });

  it("stops at the ends, and keeps what is not shown now", () => {
    expect(moved(["x"], shown, "a", -1)).toEqual(["x"]);
    expect(moved(["x"], shown, "c", 1)).toEqual(["x"]);
    expect(moved(["x", "c"], shown, "a", 1)).toEqual(["x", "b", "a", "c"]);
  });
});

it("has the timeline in Classic and the categories below in Ledger", () => {
  expect(ids(sectionsOf(false))).toBe("timeline blocks detail after");
  expect(ids(sectionsOf(true))).toBe("blocks detail categories after");
});
