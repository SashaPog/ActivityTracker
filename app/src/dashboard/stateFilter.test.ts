import { describe, expect, it } from "vitest";
import { inState } from "./stateFilter";

const entry = (name: string, active_ms: number, afk_ms: number) => ({
  name,
  active_ms,
  passive_ms: 0,
  afk_ms,
  used_ms: active_ms + afk_ms,
});

describe("inState", () => {
  const list = { total: 9, entries: [entry("a", 90, 1), entry("b", 0, 50)] };

  it("keeps the time of one state, the most of it first", () => {
    const got = inState(list, "afk");
    expect(got.entries.map((e) => [e.name, e.used_ms])).toEqual([
      ["b", 50],
      ["a", 1],
    ]);
    expect(got.total).toBe(2);
    expect(inState(list, "active").entries.map((e) => e.name)).toEqual(["a"]);
  });

  it("leaves the list alone without a state", () => {
    expect(inState(list, null)).toBe(list);
  });
});
