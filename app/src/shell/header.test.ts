import { describe, expect, it } from "vitest";
import type { RangeKind } from "../range";
import { headerText } from "./header";

const text = (
  day: string,
  kind: RangeKind,
  today: string | null = "2026-12-09",
) => headerText({ day, kind, today }, "en-GB");

describe("headerText", () => {
  it("names the current range and puts the date under it", () => {
    expect(text("2026-12-09", "day")).toEqual({
      title: "Today",
      sub: "Wed, 9 Dec 2026",
    });
    expect(text("2026-12-07", "week")).toEqual({
      title: "This week",
      sub: "7 Dec – 13 Dec 2026",
    });
  });

  it("names a past range and keeps the date under it", () => {
    expect(text("2026-12-08", "day").title).toBe("Yesterday");
    expect(text("2026-12-04", "day")).toEqual({
      title: "Fri 4 Dec",
      sub: "Fri, 4 Dec 2026",
    });
    expect(text("2026-12-01", "week")).toEqual({
      title: "Last week",
      sub: "30 Nov – 6 Dec 2026",
    });
    expect(text("2026-11-24", "week").title).toBe("Week 48");
    expect(text("2026-11-09", "month")).toEqual({
      title: "Last month",
      sub: "November 2026",
    });
    expect(text("2026-10-09", "month").title).toBe("October");
    expect(text("2026-11-09", "month", null)).toEqual({
      title: "November",
      sub: "November 2026",
    });
  });

  it("counts the days of the user's own period", () => {
    expect(text("2026-12-09", "14 days")).toEqual({
      title: "Last 14 days",
      sub: "26 Nov – 9 Dec 2026",
    });
    expect(text("2026-12-04", "3 days").title).toBe("3 days");
  });
});
