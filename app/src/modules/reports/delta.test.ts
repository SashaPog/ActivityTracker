import { describe, expect, it } from "vitest";
import { delta, deltaTone } from "./delta";

const text = (s: string) => s.replace(/[\u00a0\u202f]/g, " ");

describe("delta", () => {
  it("says how much more or less, and what is new", () => {
    expect(text(delta(5_400_000, 3_600_000))).toBe("▲ 30 min (+50 %)");
    expect(text(delta(1_800_000, 3_600_000))).toBe("▼ 30 min (-50 %)");
    expect(delta(60_000, 0)).toBe("new");
    expect(delta(0, 0)).toBe("");
  });
});

describe("deltaTone", () => {
  it("is glad of more, or of less where that is better", () => {
    expect(deltaTone(150, 100)).toBe("good");
    expect(deltaTone(150, 100, true)).toBe("bad");
    expect(deltaTone(101, 100)).toBe("flat");
    expect(deltaTone(5, 0)).toBe("flat");
  });
});
