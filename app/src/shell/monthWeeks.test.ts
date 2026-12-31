import { describe, expect, it } from "vitest";
import {
  monthAt,
  monthEdge,
  monthTop,
  scrolled,
  turned,
  weekNumber,
  weeksFrom,
} from "./monthWeeks";

describe("the calendar's weeks", () => {
  it("are six whole ones from the Monday before the month", () => {
    const weeks = weeksFrom(monthTop("2026-12-19"));
    expect(weeks.map((w) => w.number)).toEqual([49, 50, 51, 52, 53, 1]);
    expect(weeks[0]?.days[0]).toBe("2026-11-30");
    expect(weeks[4]?.days[6]).toBe("2027-01-03");
  });

  it("starts the new year's numbers with the week of its first Thursday", () => {
    expect(weekNumber("2026-12-28")).toBe(53);
    expect(weekNumber("2027-01-04")).toBe(1);
  });

  it("have an edge along the first week of a month", () => {
    // December 1 is a Tuesday, February 1 a Monday.
    expect(monthEdge("2026-11-30")).toBeUndefined();
    expect(monthEdge("2026-12-01")).toBe("corner");
    expect(monthEdge("2026-12-07")).toBe("above");
    expect(monthEdge("2026-12-08")).toBeUndefined();
    expect(monthEdge("2027-02-01")).toBe("above");
  });

  it("scroll by weeks and stop at today's month", () => {
    const december = monthTop("2026-12-10");
    expect(scrolled(december, -1, "2026-12-10")).toBe("2026-11-23");
    expect(scrolled("2026-11-23", 1, "2026-12-10")).toBe(december);
    expect(scrolled(december, 1, "2026-12-10")).toBe(december);
  });

  it("are named after the month that fills most of them", () => {
    expect(monthAt(monthTop("2026-10-20"))).toBe("2026-10-01");
    expect(monthAt("2026-10-12")).toBe("2026-10-01");
    expect(monthAt("2026-10-19")).toBe("2026-11-01");
  });

  it("go to the shown month's start first, then by whole months", () => {
    const october = monthTop("2026-10-01");
    // Two weeks into October.
    expect(turned("2026-10-12", -1)).toBe(october);
    expect(turned(october, -1)).toBe(monthTop("2026-09-01"));
    expect(turned("2026-10-12", 1)).toBe(monthTop("2026-11-01"));
    // November is named, and its start is still ahead.
    expect(turned("2026-10-19", 1)).toBe(monthTop("2026-11-01"));
    expect(turned("2026-10-19", -1)).toBe(october);
  });

  it("always move by an arrow, that way, to the start of a month", () => {
    for (
      let top = "2025-12-29";
      top < "2027-01-01";
      top = scrolled(top, 1, null)
    ) {
      const [back, on] = [turned(top, -1), turned(top, 1)];
      expect(back < top && top < on).toBe(true);
      expect([back, on].map((t) => monthTop(monthAt(t)))).toEqual([back, on]);
    }
  });
});
