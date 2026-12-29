import { describe, expect, it } from "vitest";
import { ordered } from "./order";

describe("ordered", () => {
  const items = [
    { start_ms: 2, ms: 10 },
    { start_ms: 1, ms: 30 },
    { start_ms: 3, ms: 20 },
  ];
  const starts = (order: Parameters<typeof ordered>[1]) =>
    ordered(items, order).map((i) => i.start_ms);

  it("goes by time of day or by length, both ways", () => {
    expect(starts("newest")).toEqual([3, 2, 1]);
    expect(starts("oldest")).toEqual([1, 2, 3]);
    expect(starts("longest")).toEqual([1, 3, 2]);
    expect(starts("shortest")).toEqual([2, 3, 1]);
  });
});
