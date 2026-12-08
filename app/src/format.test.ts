import { describe, expect, it } from "vitest";
import { formatDuration } from "./format";

describe("formatDuration", () => {
  it("shows seconds under a minute", () => {
    expect(formatDuration(0)).toBe("0 s");
    expect(formatDuration(45_999)).toBe("45 s");
  });

  it("shows minutes under an hour", () => {
    expect(formatDuration(60_000)).toBe("1 min");
    expect(formatDuration(12 * 60_000 + 59_000)).toBe("12 min");
  });

  it("shows hours and minutes", () => {
    expect(formatDuration(3_600_000)).toBe("1 h 0 min");
    expect(formatDuration((3 * 60 + 20) * 60_000)).toBe("3 h 20 min");
  });

  it("clamps negative input to zero", () => {
    expect(formatDuration(-5_000)).toBe("0 s");
  });
});
