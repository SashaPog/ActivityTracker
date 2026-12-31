import { describe, expect, it } from "vitest";
import type { Summary } from "../api";
import { usedParts } from "./summary";

const MIN = 60_000;

/** The Dec 8 check: 3 h 17 min active, 11 min AFK. */
const DEC8: Summary = {
  range: { from_ms: 0, to_ms: 86_400_000 },
  active_ms: 197 * MIN,
  passive_ms: 0,
  afk_ms: 11 * MIN,
  away_ms: 90 * MIN,
  desktop_ms: 7 * MIN,
  used_ms: 208 * MIN,
};

describe("usedParts", () => {
  it("parts sum to used time and shares to 100", () => {
    const parts = usedParts(DEC8);
    expect(parts.reduce((a, p) => a + p.ms, 0)).toBe(DEC8.used_ms);
    expect(parts.reduce((a, p) => a + p.pct, 0)).toBe(100);
    expect(parts.map((p) => [p.label, p.pct])).toEqual([
      ["Active", 95],
      ["Passive", 0],
      ["AFK", 5],
    ]);
  });

  it("leaves away and desktop time out", () => {
    const lots: Summary = { ...DEC8, away_ms: 999 * MIN, desktop_ms: MIN };
    const parts = usedParts(lots);
    expect(parts.map((p) => p.ms)).toEqual([197 * MIN, 0, 11 * MIN]);
  });

  it("shows a part under a minute in seconds, not as 0", () => {
    const parts = usedParts({
      active_ms: 23_000,
      passive_ms: 0,
      afk_ms: 0,
      pending_ms: 129_000,
    });
    expect(parts.map((p) => p.shownMs)).toEqual([23_000, 0, 0, 2 * MIN]);
  });

  it("can rename active, e.g. Played for games", () => {
    expect(usedParts(DEC8, { active: "Played" })[0]?.label).toBe("Played");
  });

  it("gives zero shares for no time", () => {
    const parts = usedParts({ active_ms: 0, passive_ms: 0, afk_ms: 0 });
    expect(parts.map((p) => p.pct)).toEqual([0, 0, 0]);
  });

  it("adds live pending time as its own part, still summing to used", () => {
    const parts = usedParts({ ...DEC8, pending_ms: 2 * MIN });
    expect(parts.map((p) => p.className)).toEqual([
      "active",
      "passive",
      "afk",
      "pending",
    ]);
    const used = DEC8.used_ms + 2 * MIN;
    expect(parts.reduce((a, p) => a + p.ms, 0)).toBe(used);
    expect(parts.reduce((a, p) => a + p.pct, 0)).toBe(100);
  });
});
