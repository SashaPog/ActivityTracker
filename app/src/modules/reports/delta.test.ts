import { describe, expect, it } from "vitest";
import { delta } from "./delta";

const text = (s: string) => s.replace(/[\u00a0\u202f]/g, " ");

describe("delta", () => {
  it("says how much more or less, and what is new", () => {
    expect(text(delta(5_400_000, 3_600_000))).toBe("▲ 30 min (+50 %)");
    expect(text(delta(1_800_000, 3_600_000))).toBe("▼ 30 min (-50 %)");
    expect(delta(60_000, 0)).toBe("new");
    expect(delta(0, 0)).toBe("");
  });
});
