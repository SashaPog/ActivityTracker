import { describe, expect, it } from "vitest";
import type { TimelinePiece } from "../../api";
import { activeSpan, bars, colorOf } from "./pieces";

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
      [6_000, 7_000],
    ]);
    expect(wide[0]?.piece.start_ms).toBe(1_500);
    expect(bars(pieces, { lo: 0, hi: 9_000 }, () => "x")).toHaveLength(3);
  });

  it("colors by category or by state", () => {
    const categories = [
      { id: 1, parent: null, name: "Work", color: "blue", productivity: 1 },
    ];
    expect(colorOf(piece(0, 1), "category", categories)).toBe("blue");
    expect(colorOf(piece(0, 1), "state", categories)).toBe(
      "var(--state-active)",
    );
  });

  it("spans from the first to the last used time", () => {
    expect(activeSpan(pieces)).toEqual({ lo: 0, hi: 7_000 });
    expect(activeSpan([])).toBeNull();
  });
});
