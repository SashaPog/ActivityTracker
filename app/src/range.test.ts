import { describe, expect, it } from "vitest";
import {
  containsDay,
  isAtOrAfter,
  rangeLabel,
  rangeStart,
  shiftDay,
} from "./range";

describe("rangeStart", () => {
  it("starts weeks on Monday and months on the 1st", () => {
    // 2026-12-09 is a Wednesday.
    expect(rangeStart("2026-12-09", "day")).toBe("2026-12-09");
    expect(rangeStart("2026-12-09", "week")).toBe("2026-12-07");
    expect(rangeStart("2026-12-07", "week")).toBe("2026-12-07");
    expect(rangeStart("2026-12-13", "week")).toBe("2026-12-07");
    expect(rangeStart("2026-12-09", "month")).toBe("2026-12-01");
  });

  it("crosses year boundaries", () => {
    expect(rangeStart("2027-01-01", "week")).toBe("2026-12-28");
  });

  it("rejects malformed days", () => {
    expect(() => rangeStart("2026/12/09", "week")).toThrow();
  });
});

describe("shiftDay", () => {
  it("moves by days and weeks", () => {
    expect(shiftDay("2026-12-31", "day", 1)).toBe("2027-01-01");
    expect(shiftDay("2026-03-01", "day", -1)).toBe("2026-02-28");
    expect(shiftDay("2026-12-09", "week", -1)).toBe("2026-12-02");
  });

  it("is unaffected by DST changes", () => {
    // EU DST starts 2026-03-29.
    expect(shiftDay("2026-03-28", "day", 1)).toBe("2026-03-29");
    expect(shiftDay("2026-03-29", "day", 1)).toBe("2026-03-30");
  });

  it("clamps the day when moving by months", () => {
    expect(shiftDay("2026-01-31", "month", 1)).toBe("2026-02-28");
    expect(shiftDay("2026-12-09", "month", 1)).toBe("2027-01-09");
    expect(shiftDay("2026-03-31", "month", -1)).toBe("2026-02-28");
  });
});

describe("containsDay / isAtOrAfter", () => {
  it("compare whole ranges", () => {
    expect(containsDay("2026-12-07", "week", "2026-12-09")).toBe(true);
    expect(containsDay("2026-12-06", "week", "2026-12-09")).toBe(false);
    expect(isAtOrAfter("2026-12-01", "month", "2026-12-09")).toBe(true);
    expect(isAtOrAfter("2026-11-30", "month", "2026-12-09")).toBe(false);
    expect(isAtOrAfter("2026-12-08", "day", "2026-12-09")).toBe(false);
  });
});

describe("rangeLabel", () => {
  it("labels days, weeks and months", () => {
    expect(rangeLabel("2026-12-09", "day", "en-GB")).toBe("Wed, 9 Dec 2026");
    expect(rangeLabel("2026-12-09", "week", "en-GB")).toBe(
      "7 Dec – 13 Dec 2026",
    );
    expect(rangeLabel("2026-12-09", "month", "en-GB")).toBe("December 2026");
  });
});
