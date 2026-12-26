import { describe, expect, it } from "vitest";
import { shares } from "./shares";

describe("shares", () => {
  it("leaves out empty parts and adds up to the whole", () => {
    const part = (name: string, ms: number) => ({ name, color: "", ms });
    const got = shares([
      part("a", 1),
      part("b", 0),
      part("c", 1),
      part("d", 1),
    ]);
    expect(got.map((s) => [s.name, s.share, s.from])).toEqual([
      ["a", 34, 0],
      ["c", 33, 34],
      ["d", 33, 67],
    ]);
  });
});
