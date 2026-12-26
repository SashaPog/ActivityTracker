import { describe, expect, it } from "vitest";
import { clampSpan, MIN_SPAN_MS, pan, ticks, zoomAt } from "./span";

const HOUR = 3_600_000;
const day = { lo: 0, hi: 24 * HOUR };

describe("timeline span", () => {
  it("stays inside the day and no narrower than five minutes", () => {
    expect(clampSpan({ lo: -HOUR, hi: HOUR }, day)).toEqual({
      lo: 0,
      hi: 2 * HOUR,
    });
    const narrow = clampSpan({ lo: HOUR, hi: HOUR }, day);
    expect(narrow.hi - narrow.lo).toBe(MIN_SPAN_MS);
    expect(pan({ lo: 0, hi: HOUR }, day, 30 * HOUR).hi).toBe(day.hi);
  });

  it("zooms around the instant under the cursor", () => {
    const span = { lo: 0, hi: 4 * HOUR };
    expect(zoomAt(span, day, HOUR, 0.5)).toEqual({
      lo: HOUR / 2,
      hi: 2.5 * HOUR,
    });
  });

  it("labels no more often than there is room", () => {
    expect(ticks(day, day)).toHaveLength(13);
    expect(ticks({ lo: 0, hi: 10 * 60_000 }, day)).toHaveLength(11);
  });
});
