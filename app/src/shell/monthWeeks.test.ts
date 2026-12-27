import { describe, expect, it } from "vitest";
import { monthWeeks, weekNumber } from "./monthWeeks";

describe("monthWeeks", () => {
  it("gives whole weeks from Monday that hold a day of the month", () => {
    const weeks = monthWeeks("2026-12-19");
    expect(weeks.map((w) => w.number)).toEqual([49, 50, 51, 52, 53]);
    expect(weeks[0]?.days[0]).toBe("2026-11-30");
    expect(weeks[4]?.days[6]).toBe("2027-01-03");
  });

  it("starts the new year's numbers with the week of its first Thursday", () => {
    expect(weekNumber("2026-12-28")).toBe(53);
    expect(weekNumber("2027-01-04")).toBe(1);
  });
});
