import { describe, expect, it } from "vitest";
import { holds, limited } from "./lists";

describe("long lists", () => {
  it("cuts to the limit, and 0 keeps all", () => {
    expect(limited([1, 2, 3], 2)).toEqual([1, 2]);
    expect(limited([1, 2, 3], 0)).toEqual([1, 2, 3]);
  });

  it("finds the text in any word, whatever the case", () => {
    expect(holds(" Exam ", null, "example.com")).toBe(true);
    expect(holds("", "a")).toBe(true);
    expect(holds("x", "abc", null)).toBe(false);
  });
});
