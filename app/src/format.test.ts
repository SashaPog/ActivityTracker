import { describe, expect, it } from "vitest";
import {
  dayStartHint,
  formatBytes,
  formatDuration,
  percentShares,
  splitUnits,
} from "./format";

/** "1 h 2 min" with a no-break space inside each number-unit pair. */
const nb = (s: string) => s.replace(/(\d) /g, "$1\u00a0");

describe("formatDuration", () => {
  it("never breaks between a number and its unit", () => {
    const out = formatDuration(3_600_000 + 47 * 60_000 + 47_000, {
      seconds: true,
    });
    expect(out).toBe("1\u00a0h 47\u00a0min 47\u00a0s");
    expect(out.split(" ")).toEqual(["1\u00a0h", "47\u00a0min", "47\u00a0s"]);
  });

  it("shows seconds under a minute", () => {
    expect(formatDuration(0)).toBe(nb("0 s"));
    expect(formatDuration(45_999)).toBe(nb("45 s"));
  });

  it("shows minutes under an hour", () => {
    expect(formatDuration(60_000)).toBe(nb("1 min"));
    expect(formatDuration(12 * 60_000 + 59_000)).toBe(nb("12 min"));
  });

  it("shows hours and minutes", () => {
    expect(formatDuration(3_600_000)).toBe(nb("1 h 0 min"));
    expect(formatDuration((3 * 60 + 20) * 60_000)).toBe(nb("3 h 20 min"));
  });

  it("adds seconds for live timers", () => {
    const s = { seconds: true };
    expect(formatDuration(45_999, s)).toBe(nb("45 s"));
    expect(formatDuration(54 * 60_000 + 12_500, s)).toBe(nb("54 min 12 s"));
    expect(formatDuration(3_600_000 + 2 * 60_000 + 3_000, s)).toBe(
      nb("1 h 2 min 3 s"),
    );
    expect(formatDuration(3_600_000, s)).toBe(nb("1 h 0 min 0 s"));
  });

  it("clamps negative input to zero", () => {
    expect(formatDuration(-5_000)).toBe(nb("0 s"));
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

describe("splitUnits", () => {
  it("rounds parts so they add up to their rounded-down sum", () => {
    // 1.6 s + 1.6 s + 1.6 s = 4.8 s, shown as 4 s: 2 + 1 + 1.
    expect(splitUnits([1600, 1600, 1600], 1000)).toEqual([2000, 1000, 1000]);
    expect(splitUnits([59_999, 1], 1000)).toEqual([60_000, 0]);
    const parts = [197 * 60_000 + 59_400, 0, 11 * 60_000 + 700];
    const shown = splitUnits(parts, 1000);
    const sum = parts.reduce((a, b) => a + b, 0);
    expect(shown.reduce((a, b) => a + b, 0)).toBe(
      Math.floor(sum / 1000) * 1000,
    );
  });

  it("works in minutes and with empty input", () => {
    expect(splitUnits([90_000, 90_000], 60_000)).toEqual([120_000, 60_000]);
    expect(splitUnits([0, 0], 1000)).toEqual([0, 0]);
    expect(splitUnits([-5, 3000], 1000)).toEqual([0, 3000]);
  });
});

describe("dayStartHint", () => {
  it("names the hour unless days start at midnight", () => {
    expect(dayStartHint(4)).toBe("Day starts at 04:00");
    expect(dayStartHint(12)).toBe("Day starts at 12:00");
    expect(dayStartHint(0)).toBeNull();
  });
});

describe("formatBytes", () => {
  it("uses SI units", () => {
    expect(formatBytes(0)).toBe("0\u00a0B");
    expect(formatBytes(512_400)).toBe("512\u00a0KB");
    expect(formatBytes(163_840_000)).toBe("163.8\u00a0MB");
    expect(formatBytes(2_500_000_000)).toBe("2.5\u00a0GB");
  });
});
