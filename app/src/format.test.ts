import { describe, expect, it } from "vitest";
import { dayStartHint, formatDuration, percentShares } from "./format";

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

describe("percentShares", () => {
  it("rounds to whole percent that sum to 100", () => {
    expect(percentShares([1, 1, 1])).toEqual([34, 33, 33]);
    expect(percentShares([2, 1, 1])).toEqual([50, 25, 25]);
    expect(percentShares([994, 6, 0])).toEqual([99, 1, 0]);
  });

  it("gives zeros for an empty total and ignores negatives", () => {
    expect(percentShares([0, 0, 0])).toEqual([0, 0, 0]);
    expect(percentShares([-5, 10])).toEqual([0, 100]);
  });
});

describe("dayStartHint", () => {
  it("names the hour unless days start at midnight", () => {
    expect(dayStartHint(4)).toBe("Day starts at 04:00");
    expect(dayStartHint(12)).toBe("Day starts at 12:00");
    expect(dayStartHint(0)).toBeNull();
  });
});
