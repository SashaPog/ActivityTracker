import { drawn } from "../../site/color";
import { describe, expect, it } from "vitest";
import type { TimelinePiece } from "../../api";
import { activeSpan, bars, colorOf, categoryLegend, rows } from "./pieces";
import { stretchAt, wholeStretches } from "../../strip/stretches";

const piece = (
  start_ms: number,
  end_ms: number,
  more: Partial<TimelinePiece> = {},
): TimelinePiece => ({
  start_ms,
  end_ms,
  layer: "main",
  state: "active",
  kind: "app",
  name: "Editor",
  value: "editor.exe",
  title: null,
  url: null,
  category: 1,
  level: 0,
  ...more,
});

describe("timeline pieces", () => {
  const pieces = [
    piece(0, 1_000),
    piece(1_500, 5_000),
    piece(5_000, 6_000, { state: "away", kind: "nobody" }),
    piece(6_000, 7_000),
  ];

  it("merges what can't be told apart at this zoom", () => {
    const wide = bars(pieces, { lo: 0, hi: 900_000 }, () => "x");
    expect(wide.map((b) => [b.start_ms, b.end_ms])).toEqual([
      [0, 5_000],
      [5_000, 6_000],
      [6_000, 7_000],
    ]);
    expect(bars(pieces, { lo: 0, hi: 9_000 }, () => "x")).toHaveLength(4);
  });

  it("joins one window into one stretch whatever its titles did", () => {
    const whole = wholeStretches([
      piece(0, 60_000, { title: "a" }),
      piece(60_000, 300_000, { title: "b", state: "passive" }),
      piece(310_000, 320_000, { title: "c" }),
      piece(320_000, 330_000, { name: "Chat", value: "chat.exe" }),
      piece(330_000, 340_000),
    ]);
    expect(whole.map((s) => [s.name, s.start_ms, s.end_ms])).toEqual([
      ["Editor", 0, 320_000],
      ["Chat", 320_000, 330_000],
      ["Editor", 330_000, 340_000],
    ]);
    expect(whole[0]?.title).toBe("b");
    expect(stretchAt(whole, 100, 0)?.end_ms).toBe(320_000);
    expect(stretchAt(whole, 341_000, 2_000)?.start_ms).toBe(330_000);
    expect(stretchAt(whole, 400_000, 2_000)).toBeUndefined();
  });

  it("colors by category or by state", () => {
    const categories = [
      { id: 1, parent: null, name: "Work", color: "blue", productivity: 1 },
    ];
    expect(colorOf(piece(0, 1), "category", categories)).toBe(drawn("blue"));
    expect(colorOf(piece(0, 1), "state", categories)).toBe(
      "var(--state-active)",
    );
  });

  it("spans from the first to the last used time", () => {
    expect(activeSpan(pieces)).toEqual({ lo: 0, hi: 7_000 });
    expect(activeSpan([])).toBeNull();
  });
});

describe("the legend by category", () => {
  it("names every color of the strip", () => {
    const work = { id: 1, parent: null, name: "Work", color: "red" };
    const pieces = [
      { kind: "nobody", state: "afk", category: null },
      { kind: "app", state: "active", category: null },
      { kind: "site", state: "active", category: 1 },
      { kind: "private", state: "active", category: null },
    ] as Parameters<typeof categoryLegend>[0];
    const found = categoryLegend(pieces, [{ ...work, productivity: 1 }]);
    expect(found.map(([label]) => label)).toEqual([
      "Work",
      "AFK",
      "Uncategorized",
      "Private time",
    ]);
  });
});

describe("rows", () => {
  const sound = (start_ms: number, end_ms: number, name: string) =>
    piece(start_ms, end_ms, { layer: "bg_audio", name, value: name });

  it("needs a second row only where two sources overlap", () => {
    const found = rows([
      sound(0, 100_000, "Music"),
      sound(50_000, 80_000, "Chat"),
      sound(100_000, 200_000, "Music"),
      sound(300_000, 400_000, "Chat"),
    ]);
    expect(found.map((row) => row.map((p) => [p.name, p.start_ms]))).toEqual([
      [
        ["Music", 0],
        ["Music", 100_000],
        ["Chat", 300_000],
      ],
      [["Chat", 50_000]],
    ]);
  });

  it("keeps one row when one source hands over to the next", () => {
    const found = rows([
      sound(0, 60_000, "Video"),
      sound(55_000, 200_000, "Music"),
    ]);
    expect(found.map((row) => row.map((p) => [p.name, p.end_ms]))).toEqual([
      [
        ["Video", 55_000],
        ["Music", 200_000],
      ],
    ]);
  });
});
