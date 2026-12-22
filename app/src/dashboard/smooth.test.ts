import { describe, expect, it, vi } from "vitest";
import type { StripBar, StripState } from "../api";
import { MinHeap } from "./minHeap";
import { smoothBars } from "./smooth";

const SEC = 1000;
const MIN = 60 * SEC;
const HOUR = 60 * MIN;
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

  it("gives nothing for no bars, and drops empty ones", () => {
    expect(smoothBars([])).toEqual([]);
    expect(smoothBars([bar(5, 5, "active")])).toEqual([]);
  });

  it("takes bars in any order", () => {
    expect(
      smoothBars([bar(HOUR, 2 * HOUR, "afk"), bar(0, HOUR, "active")]),
    ).toEqual([bar(0, HOUR, "active"), bar(HOUR, 2 * HOUR, "afk")]);
  });
});

/**
 * The first version of `smoothBars`, as it was before R.17.4: each step
 * looked at every bar again. It is the proof that the fast one gives the
 * same bars.
 */
const refLength = (b: StripBar) => b.end_ms - b.start_ms;

function refMergeSame(list: StripBar[]): StripBar[] {
  const out: StripBar[] = [];
  for (const b of list) {
    const last = out[out.length - 1] as StripBar | undefined;
    if (last && last.state === b.state && b.start_ms <= last.end_ms) {
      last.end_ms = Math.max(last.end_ms, b.end_ms);
    } else {
      out.push({ ...b });
    }
  }
  return out;
}

function refCloseGaps(bars: readonly StripBar[], gapMs: number): StripBar[] {
  const closed = [...bars]
    .filter((b) => b.end_ms > b.start_ms)
    .sort((a, b) => a.start_ms - b.start_ms)
    .map((b) => ({ ...b }));
  closed.forEach((cur, i) => {
    const next = closed[i + 1] as StripBar | undefined;
    const gap = next ? next.start_ms - cur.end_ms : 0;
    if (next && gap > 0 && gap < gapMs) cur.end_ms = next.start_ms;
  });
  return closed;
}

interface RefPick {
  i: number;
  prev?: StripBar;
  next?: StripBar;
}

/** The neighbours of `out[i]` that touch it and are not pending. */
function refNeighbours(out: StripBar[], i: number) {
  const b = out[i];
  const p = out[i - 1] as StripBar | undefined;
  const n = out[i + 1] as StripBar | undefined;
  return {
    prev: p && p.state !== "pending" && p.end_ms === b.start_ms ? p : undefined,
    next: n && n.state !== "pending" && n.start_ms === b.end_ms ? n : undefined,
  };
}

/** The shortest bar under `minMs` that has a touching neighbour. */
function refPick(out: StripBar[], minMs: number): RefPick | undefined {
  let pick: RefPick | undefined;
  let pickLen = Infinity;
  for (const [i, b] of out.entries()) {
    if (refLength(b) >= minMs || refLength(b) >= pickLen) continue;
    if (b.state === "pending") continue;
    const { prev, next } = refNeighbours(out, i);
    if (!prev && !next) continue;
    pick = { i, prev, next };
    pickLen = refLength(b);
  }
  return pick;
}

function referenceSmooth(
  bars: readonly StripBar[],
  gapMs = 60_000,
  minMs = 60_000,
): StripBar[] {
  let out = refMergeSame(refCloseGaps(bars, gapMs));
  for (let pick = refPick(out, minMs); pick; pick = refPick(out, minMs)) {
    const { i, prev, next } = pick;
    const b = out.splice(i, 1)[0];
    if (prev && (!next || refLength(prev) >= refLength(next))) {
      prev.end_ms = b.end_ms;
    } else if (next) {
      next.start_ms = b.start_ms;
    }
    out = refMergeSame(out);
  }
  return out;
}

/** A small deterministic random generator (mulberry32). */
function random(seed: number): () => number {
  let a = seed;
  return () => {
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

const STATES: StripState[] = [
  "active",
  "passive",
  "afk",
  "away",
  "desktop",
  "pending",
];

/** The gap before a bar: none, under a minute, or long. */
function gapBefore(roll: number, next: () => number): number {
  if (roll < 0.5) return 0;
  return roll < 0.8 ? Math.floor(next() * 59_000) : 5 * MIN;
}

/**
 * A day of `count` bars that do not overlap: short and long ones, touching
 * and with gaps, many slivers, a few pending.
 */
function randomDay(seed: number, count: number): StripBar[] {
  const next = random(seed);
  const bars: StripBar[] = [];
  let t = 0;
  for (let i = 0; i < count; i++) {
    const roll = next();
    // Touching, a gap under a minute, or a long gap.
    t += gapBefore(roll, next);
    const len = next() < 0.6 ? 1 + Math.floor(next() * 90_000) : 2 * MIN;
    const state =
      STATES[Math.floor(next() * (next() < 0.1 ? 6 : 5))] ?? "active";
    bars.push(bar(t, t + len, state));
    t += len;
  }
  return bars;
}

describe("smoothBars against the first version", () => {
  it("gives the same bars on 600 random days", () => {
    for (let seed = 1; seed <= 600; seed++) {
      const day = randomDay(seed, 5 + (seed % 60));
      expect(smoothBars(day), `seed ${String(seed)}`).toEqual(
        referenceSmooth(day),
      );
    }
  });

  it("gives the same bars with other limits", () => {
    for (let seed = 1; seed <= 100; seed++) {
      const day = randomDay(1000 + seed, 40);
      expect(smoothBars(day, 10_000, 5 * MIN)).toEqual(
        referenceSmooth(day, 10_000, 5 * MIN),
      );
    }
  });
});

describe("smoothBars work", () => {
  it("queues and takes each bar a few times at most, so it stays near n log n", () => {
    const push = vi.spyOn(MinHeap.prototype, "push");
    const pop = vi.spyOn(MinHeap.prototype, "pop");
    const steps = (count: number) => {
      push.mockClear();
      pop.mockClear();
      smoothBars(randomDay(7, count));
      return push.mock.calls.length + pop.mock.calls.length;
    };
    const small = steps(1000);
    const big = steps(4000);
    // A scan of all bars at each step would make this ratio 16.
    expect(big / small).toBeLessThan(5);
    expect(big).toBeLessThan(4000 * 12);
    push.mockRestore();
    pop.mockRestore();
  });

  it("smooths 4,000 bars into fewer", () => {
    const day = randomDay(11, 4000);
    expect(smoothBars(day).length).toBeLessThan(day.length);
  });
});
