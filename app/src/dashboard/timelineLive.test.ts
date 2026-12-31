import { describe, expect, it } from "vitest";
import type { Live, Timeline, TimelinePiece } from "../api";
import { asOfNow, goesOn, wholeStretches } from "../strip/stretches";
import { timelineWithLive } from "./timelineLive";

const D = Date.UTC(2026, 11, 9, 4);
const range = { from_ms: D, to_ms: D + 86_400_000 };
const at = (s: number) => D + s * 1000;

const piece = (
  from: number,
  to: number,
  more: Partial<TimelinePiece> = {},
): TimelinePiece => ({
  start_ms: at(from),
  end_ms: at(to),
  layer: "main",
  state: "active",
  kind: "app",
  name: "Code",
  value: "code.exe",
  title: null,
  url: null,
  category: null,
  level: null,
  ...more,
});

const live = (settled: number, pieces: TimelinePiece[]) =>
  ({ settled_ms: at(settled), days: [{ range, pieces }] }) as unknown as Live;

const stored: Timeline = {
  range,
  pieces: [
    piece(0, 65, { title: "main.rs", category: 3, level: 1 }),
    piece(0, 50, { layer: "bg_audio", name: "Player", value: "player.exe" }),
  ],
};
const spans = (t: Timeline) =>
  t.pieces.map((p) => [p.name, p.start_ms - D, p.end_ms - D, p.category]);

describe("timelineWithLive", () => {
  it("puts the live time after the settled point, counted once", () => {
    const t = timelineWithLive(stored, live(60, [piece(60, 68)]));
    expect(spans(t)).toEqual([
      ["Code", 0, 60_000, 3],
      ["Code", 60_000, 68_000, 3],
      ["Player", 0, 50_000, null],
    ]);
    const [main] = wholeStretches(t.pieces);
    expect(main).toMatchObject({ end_ms: at(68), title: "main.rs" });
  });

  it("gives an app that is new its own piece at once", () => {
    const fresh = piece(60, 62, { name: "Paint", value: "paint.exe" });
    const t = timelineWithLive(stored, live(60, [fresh]));
    expect(spans(t)[1]).toEqual(["Paint", 60_000, 62_000, null]);
  });

  it("leaves a day without live time as it is stored", () => {
    expect(timelineWithLive(stored, null)).toBe(stored);
    const other = { ...stored, range: { from_ms: 0, to_ms: 1 } };
    expect(timelineWithLive(other, live(60, [piece(60, 68)]))).toBe(other);
  });
});

describe("a stretch that goes on", () => {
  it("is shown with the end it has now, one that is over is not", () => {
    const before = [piece(0, 60), piece(60, 65, { value: "paint.exe" })];
    const now = [piece(0, 60), piece(60, 70, { value: "paint.exe" })];
    expect(goesOn(before[0], before)).toBe(false);
    expect(goesOn(before[1], before)).toBe(true);
    expect(asOfNow(now, before[1])?.end_ms).toBe(at(70));
    expect(asOfNow([], before[1])).toBe(before[1]);
  });
});
