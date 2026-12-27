import { describe, expect, it } from "vitest";
import type { GameSession } from "../api";
import { pickSessions } from "./sessions";

const session = (start_ms: number, minutes: number): GameSession => ({
  run: {
    start_ms,
    end_ms: start_ms + minutes * 60_000,
    name: "Stardew Valley",
    color: null,
  },
  active_ms: 0,
  passive_ms: 0,
  afk_ms: 0,
});

describe("pickSessions", () => {
  const all = [session(0, 12), session(1, 2), session(2, 40)];

  it("hides the short ones and keeps the order by date", () => {
    expect(pickSessions(all, 10, "date")).toEqual({
      shown: [all[0], all[2]],
      hidden: 1,
    });
  });

  it("puts the longest first, and leaves the given list as it was", () => {
    expect(pickSessions(all, 0, "length").shown).toEqual([
      all[2],
      all[0],
      all[1],
    ]);
    expect(all[0]?.run.start_ms).toBe(0);
  });
});
