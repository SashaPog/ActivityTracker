import { describe, expect, it } from "vitest";
import type { TimelinePiece } from "../../api";
import { nameOf, parts, stretches } from "./groups";

const HOUR = 3_600_000;
const start = new Date(2026, 11, 9, 4).getTime();

const piece = (
  hour: number,
  hours: number,
  name: string,
  state: TimelinePiece["state"] = "active",
): TimelinePiece => ({
  start_ms: start + hour * HOUR,
  end_ms: start + (hour + hours) * HOUR,
  layer: "main",
  state,
  kind: "app",
  name,
  value: name,
  title: null,
  url: null,
  category: null,
  level: null,
});

describe("day book", () => {
  it("merges neighbours of one name, not over a long break", () => {
    const pieces = [piece(5, 1, "a"), piece(6, 1, "a"), piece(8, 1, "a")];
    const found = stretches(pieces, (p) => p.name);
    expect(found.map((s) => s.ms)).toEqual([2 * HOUR, HOUR]);
  });

  it("counts a stretch in the part where it starts", () => {
    const pieces = [piece(7, 2, "a"), piece(9, 1, "b"), piece(21, 1, "c")];
    const found = parts(
      stretches(
        pieces,
        nameOf("app", (p) => p.name),
      ),
      start,
    );
    expect(found.map((p) => [p.name, p.ms])).toEqual([
      ["Morning", 2 * HOUR],
      ["Afternoon", HOUR],
      ["Evening", HOUR],
    ]);
  });
});
