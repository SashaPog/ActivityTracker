import { describe, expect, it } from "vitest";
import { headerText } from "./header";

describe("headerText", () => {
  it("names the current range and puts the date under it", () => {
    expect(headerText("2026-12-09", "day", "2026-12-09", 4, "en-GB")).toEqual({
      title: "Today",
      sub: "Wed, 9 Dec 2026 · day starts at 04:00",
    });
    expect(headerText("2026-12-07", "week", "2026-12-09", 0, "en-GB")).toEqual({
      title: "This week",
      sub: "7 Dec – 13 Dec 2026",
    });
  });

  it("uses the date as the title for other ranges", () => {
    expect(headerText("2026-12-08", "day", "2026-12-09", 4, "en-GB")).toEqual({
      title: "Tue, 8 Dec 2026",
      sub: "Day starts at 04:00",
    });
    expect(headerText("2026-11-09", "month", null, null, "en-GB")).toEqual({
      title: "November 2026",
      sub: "",
    });
  });
});
