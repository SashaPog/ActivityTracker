import { describe, expect, it } from "vitest";
import { barLabel, everyDay } from "./counts";

describe("everyDay", () => {
  it("adds the days between that had none", () => {
    const given = [
      { label: "2026-11-30", count: 2 },
      { label: "2026-12-02", count: 1 },
    ];
    expect(everyDay(given)).toEqual([
      given[0],
      { label: "2026-12-01", count: 0 },
      given[1],
    ]);
  });

  it("leaves hours as they are, named as they are", () => {
    const hours = [{ label: "09:00", count: 3 }];
    expect(everyDay(hours)).toBe(hours);
    expect(barLabel("09:00")).toBe("09:00");
    expect(barLabel("2026-12-01", "en-US")).toBe("Dec 1");
  });
});
