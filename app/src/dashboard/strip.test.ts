import { describe, expect, it } from "vitest";
import type { DayStrip } from "../api";
import { dayLabel, hourTicks, stripRects } from "./strip";

const MIN = 60_000;
const HOUR = 60 * MIN;
/** 2026-12-09 04:00 at UTC+2 (02:00 UTC). */
const START = Date.UTC(2026, 11, 9, 2);
const at = (h: number, m = 0) => START + h * HOUR + m * MIN;

/**
 * A fixture day as `stats_strips` returns it: work, an AFK gap, a locked
 * lunch break (away), desktop time, passive video, and nothing tracked in
 * between.
 */
const FIXTURE: DayStrip = {
  day: "2026-12-09",
  range: { from_ms: START, to_ms: START + 24 * HOUR },
  bars: [
    { start_ms: at(0), end_ms: at(0, 30), state: "active" },
    { start_ms: at(5), end_ms: at(7), state: "active" },
    { start_ms: at(7), end_ms: at(7, 20), state: "afk" },
    { start_ms: at(7, 20), end_ms: at(8, 30), state: "away" },
    { start_ms: at(8, 30), end_ms: at(8, 36), state: "desktop" },
    { start_ms: at(16), end_ms: at(18), state: "passive" },
  ],
};

/** Rects rounded to 0.01 % of the day, for a readable snapshot. */
function snapshot(strip: DayStrip) {
  return stripRects(strip).map((r) => [
    r.state,
    Math.round(r.x0 * 10_000) / 100,
    Math.round(r.x1 * 10_000) / 100,
  ]);
}

describe("stripRects", () => {
  it("places AFK and away gaps at their share of the day", () => {
    expect(snapshot(FIXTURE)).toEqual([
      ["active", 0, 2.08],
      ["active", 20.83, 29.17],
      ["afk", 29.17, 30.56],
      ["away", 30.56, 35.42],
      ["desktop", 35.42, 35.83],
      ["passive", 66.67, 75],
    ]);
  });

  it("clips bars to the day and drops those outside it", () => {
    const strip: DayStrip = {
      ...FIXTURE,
      bars: [
        { start_ms: at(-2), end_ms: at(-1), state: "active" },
        { start_ms: at(-1), end_ms: at(6), state: "afk" },
        { start_ms: at(18), end_ms: at(30), state: "away" },
        { start_ms: at(3), end_ms: at(3), state: "active" },
      ],
    };
    expect(snapshot(strip)).toEqual([
      ["afk", 0, 25],
      ["away", 75, 100],
    ]);
  });

  it("gives nothing for an empty range", () => {
    expect(
      stripRects({ ...FIXTURE, range: { from_ms: START, to_ms: START } }),
    ).toEqual([]);
  });
});

describe("hourTicks", () => {
  const utc = (ms: number) => new Date(ms).toISOString().slice(11, 16);

  it("labels every 4 hours from the day start, plus the end", () => {
    expect(hourTicks(FIXTURE.range, 4, utc)).toEqual([
      { x: 0, label: "02:00" },
      { x: 1 / 6, label: "06:00" },
      { x: 2 / 6, label: "10:00" },
      { x: 3 / 6, label: "14:00" },
      { x: 4 / 6, label: "18:00" },
      { x: 5 / 6, label: "22:00" },
      { x: 1, label: "02:00" },
    ]);
  });

  it("skips a tick that would crowd the end of a 25-hour day", () => {
    const long = { from_ms: START, to_ms: START + 25 * HOUR };
    expect(hourTicks(long, 4, utc).map((t) => t.label)).toEqual([
      "02:00",
      "06:00",
      "10:00",
      "14:00",
      "18:00",
      "22:00",
      "03:00",
    ]);
  });
});

describe("dayLabel", () => {
  it("shows the weekday and day of month", () => {
    expect(dayLabel("2026-12-07", "en-US")).toBe("7 Mon");
  });
});
