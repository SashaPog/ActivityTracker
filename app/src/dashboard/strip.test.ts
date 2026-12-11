import { describe, expect, it } from "vitest";
import type { DayStrip, StripBar, StripState } from "../api";
import {
  dayLabel,
  fitDay,
  fitSpan,
  hourTicks,
  hoverAt,
  smoothBars,
  stripRects,
  tickStepHours,
  tooltipBelow,
} from "./strip";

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

const SEC = 1000;
const bar = (start: number, end: number, state: StripState): StripBar => ({
  start_ms: start,
  end_ms: end,
  state,
});

describe("smoothBars", () => {
  it("joins same-state bars across gaps under a minute only", () => {
    expect(
      smoothBars([
        bar(0, 10 * MIN, "active"),
        bar(10 * MIN + 30 * SEC, 20 * MIN, "active"),
        bar(22 * MIN, 30 * MIN, "active"),
      ]),
    ).toEqual([bar(0, 20 * MIN, "active"), bar(22 * MIN, 30 * MIN, "active")]);
  });

  it("closes short gaps between different states", () => {
    expect(
      smoothBars([
        bar(0, 10 * MIN, "active"),
        bar(10 * MIN + 30 * SEC, 20 * MIN, "afk"),
      ]),
    ).toEqual([
      bar(0, 10 * MIN + 30 * SEC, "active"),
      bar(10 * MIN + 30 * SEC, 20 * MIN, "afk"),
    ]);
  });

  it("absorbs a sliver, and its two same-state neighbours join", () => {
    expect(
      smoothBars([
        bar(0, 10 * MIN, "active"),
        bar(10 * MIN, 10 * MIN + 40 * SEC, "afk"),
        bar(10 * MIN + 40 * SEC, 20 * MIN, "active"),
      ]),
    ).toEqual([bar(0, 20 * MIN, "active")]);
  });

  it("gives a sliver to its longer neighbour", () => {
    expect(
      smoothBars([
        bar(0, 10 * MIN, "active"),
        bar(10 * MIN, 10 * MIN + 30 * SEC, "desktop"),
        bar(10 * MIN + 30 * SEC, 12 * MIN, "afk"),
      ]),
    ).toEqual([
      bar(0, 10 * MIN + 30 * SEC, "active"),
      bar(10 * MIN + 30 * SEC, 12 * MIN, "afk"),
    ]);
  });

  it("keeps a short bar with no neighbour", () => {
    const alone = [bar(0, 30 * SEC, "active"), bar(HOUR, 2 * HOUR, "active")];
    expect(smoothBars(alone)).toEqual(alone);
  });

  it("turns a run of slivers into one bar over the same span", () => {
    const slivers: StripBar[] = [];
    for (let t = 0; t < 10 * MIN; t += 20 * SEC) {
      slivers.push(
        bar(t, t + 20 * SEC, slivers.length % 2 ? "desktop" : "active"),
      );
    }
    const out = smoothBars(slivers);
    expect(out).toHaveLength(1);
    expect(out[0]).toMatchObject({ start_ms: 0, end_ms: 10 * MIN });
    expect(slivers[0]).toEqual(bar(0, 20 * SEC, "active")); // input untouched
  });

  it("keeps a short live pending tail, and gives it nothing", () => {
    const bars = [
      bar(0, 10 * MIN, "active"),
      bar(10 * MIN, 10 * MIN + 20 * SEC, "desktop"),
      bar(10 * MIN + 20 * SEC, 10 * MIN + 50 * SEC, "pending"),
    ];
    expect(smoothBars(bars)).toEqual([
      bar(0, 10 * MIN + 20 * SEC, "active"),
      bar(10 * MIN + 20 * SEC, 10 * MIN + 50 * SEC, "pending"),
    ]);
  });

  it("keeps the fixture day as it is (nothing short, no small gaps)", () => {
    expect(smoothBars(FIXTURE.bars)).toEqual(FIXTURE.bars);
  });
});

describe("hoverAt", () => {
  const strip: DayStrip = {
    ...FIXTURE,
    bars: [
      bar(at(5), at(7), "active"),
      bar(at(7), at(7) + 40 * SEC, "afk"), // a sliver, drawn as active
      bar(at(7) + 40 * SEC, at(8), "active"),
      bar(at(10), at(11), "passive"),
    ],
  };
  const shown = smoothBars(strip.bars);
  const now = at(20);
  const snap = 2 * MIN;
  const hover = (t: number) => hoverAt(strip, shown, t, snap, now);

  it("shows the exact bar under the cursor, even a smoothed-away sliver", () => {
    expect(shown).toHaveLength(2);
    expect(hover(at(6))).toEqual({ kind: "bar", bar: strip.bars[0] });
    expect(hover(at(7) + 20 * SEC)).toEqual({
      kind: "bar",
      bar: strip.bars[1],
    });
  });

  it("snaps to a bar near the cursor", () => {
    expect(hover(at(8, 1))).toEqual({ kind: "bar", bar: strip.bars[2] });
    expect(hover(at(9, 59))).toEqual({ kind: "bar", bar: strip.bars[3] });
  });

  it("shows the no-data stretch away from bars", () => {
    expect(hover(at(9))).toEqual({
      kind: "no_data",
      start_ms: at(8),
      end_ms: at(10),
    });
    expect(hover(at(1))).toEqual({
      kind: "no_data",
      start_ms: at(0),
      end_ms: at(5),
    });
    expect(hover(at(15))).toEqual({
      kind: "no_data",
      start_ms: at(11),
      end_ms: now,
    });
  });

  it("shows nothing in the future or outside the day", () => {
    expect(hover(at(21))).toBeNull();
    expect(hover(at(-1))).toBeNull();
  });
});

describe("tooltipBelow", () => {
  it("goes below when the legend leaves no room above", () => {
    // Strip top at 300, legend ends at 290: 10 px of room for a 30 px tip.
    expect(tooltipBelow(300, 290, 30)).toBe(true);
    // A week row further down: plenty of room.
    expect(tooltipBelow(400, 290, 30)).toBe(false);
    expect(tooltipBelow(326, 290, 30)).toBe(false);
    expect(tooltipBelow(325, 290, 30)).toBe(true);
  });

  it("goes below near the top of the window", () => {
    expect(tooltipBelow(20, undefined, 30)).toBe(true);
    expect(tooltipBelow(20, -500, 30)).toBe(true);
    expect(tooltipBelow(200, undefined, 30)).toBe(false);
  });
});

describe("Active hours (task 4.8)", () => {
  const day = (
    d: string,
    from: number,
    bars: [number, number, StripState][],
  ): DayStrip => ({
    day: d,
    range: { from_ms: from, to_ms: from + 24 * HOUR },
    bars: bars.map(([s, e, state]) => ({
      start_ms: from + s,
      end_ms: from + e,
      state,
    })),
  });

  it("pads by 15 min and rounds out to the hour", () => {
    // Tracked 05:10–19:50 from the day start: 04:55 → 04:00, 20:05 → 21:00.
    const d = day("2026-12-09", START, [
      [5 * HOUR + 10 * MIN, 9 * HOUR, "active"],
      [12 * HOUR, 19 * HOUR + 50 * MIN, "passive"],
    ]);
    expect(fitSpan([d])).toEqual({ from: 4 * HOUR, to: 21 * HOUR });
    // Exactly on the hour still gets its padding.
    const e = day("2026-12-09", START, [[5 * HOUR, 6 * HOUR, "active"]]);
    expect(fitSpan([e])).toEqual({ from: 4 * HOUR, to: 7 * HOUR });
  });

  it("clamps to the day, ignores away, and an empty day keeps the whole day", () => {
    const d = day("2026-12-09", START, [
      [0, 10 * MIN, "active"],
      [23 * HOUR + 55 * MIN, 24 * HOUR, "desktop"],
    ]);
    expect(fitSpan([d])).toEqual({ from: 0, to: 24 * HOUR });
    const locked = day("2026-12-09", START, [[1 * HOUR, 9 * HOUR, "away"]]);
    expect(fitSpan([locked])).toBeNull();
    expect(fitSpan([day("2026-12-09", START, [])])).toBeNull();
    expect(fitDay(locked, null)).toBe(locked);
  });

  it("the week shares one span; each day is cut to it", () => {
    const d1 = day("2026-12-07", START, [[9 * HOUR, 12 * HOUR, "active"]]);
    const d2 = day("2026-12-08", START + 24 * HOUR, [
      [14 * HOUR, 22 * HOUR + 30 * MIN, "afk"],
    ]);
    const span = fitSpan([d1, d2]);
    expect(span).toEqual({ from: 8 * HOUR, to: 23 * HOUR });
    expect(fitDay(d2, span).range).toEqual({
      from_ms: START + 32 * HOUR,
      to_ms: START + 47 * HOUR,
    });
    // Bars outside the span are clipped when drawn.
    const r = stripRects(fitDay(d1, { from: 10 * HOUR, to: 11 * HOUR }));
    expect(r).toEqual([
      expect.objectContaining({ x0: 0, x1: 1, state: "active" }),
    ]);
  });

  it("hour labels follow the fitted span", () => {
    const fitted = { from_ms: START + 5 * HOUR, to_ms: START + 15 * HOUR };
    expect(tickStepHours(fitted)).toBe(2);
    const ticks = hourTicks(fitted, 2, (ms) => String((ms - START) / HOUR));
    expect(ticks.map((t) => t.label)).toEqual([
      "5",
      "7",
      "9",
      "11",
      "13",
      "15",
    ]);
    expect(ticks[0].x).toBe(0);
    expect(ticks[ticks.length - 1].x).toBe(1);
    expect(tickStepHours({ from_ms: 0, to_ms: 5 * HOUR })).toBe(1);
    expect(tickStepHours({ from_ms: 0, to_ms: 16 * HOUR })).toBe(3);
    expect(tickStepHours({ from_ms: 0, to_ms: 24 * HOUR })).toBe(4);
  });
});
