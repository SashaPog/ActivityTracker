import { describe, expect, it } from "vitest";
import { barLabel, rangeCounts } from "./counts";

describe("rangeCounts", () => {
  it("has every day of the week, the empty and the coming ones as 0", () => {
    const given = [{ label: "2026-12-08", count: 2 }];
    const week = rangeCounts(given, "week", "2026-12-09");
    expect(week.map((c) => c.count)).toEqual([0, 2, 0, 0, 0, 0, 0]);
    expect(week[0]?.label).toBe("2026-12-07");
    expect(rangeCounts([], "month", "2026-02-10")).toHaveLength(28);
  });

  it("leaves the hours of a day as they are", () => {
    const hours = [{ label: "09:00", count: 1 }];
    expect(rangeCounts(hours, "day", "2026-12-09")).toBe(hours);
  });
});

describe("barLabel", () => {
  it("names a day and leaves an hour", () => {
    expect(barLabel("09:00")).toBe("09:00");
    expect(barLabel("2026-12-01", "en-US")).toBe("Dec 1");
  });
});
