import { describe, expect, it } from "vitest";
import type { PlayedRow } from "../../api";
import { playedRows, playedViews } from "./playedViews";

const row = (name: string, watching: boolean): PlayedRow => ({
  watching,
  name,
  title: null,
  ms: 1,
  start_ms: 0,
  end_ms: 1,
  days: 0,
  playing: false,
});

const played = {
  stretches: [row("a", true), { ...row("b", false), start_ms: 5 }],
  sources: [row("c", false), row("d", true)],
};

const names = (rows: PlayedRow[]) => rows.map((r) => r.name);

describe("playedRows", () => {
  it("lists a day's stretches newest first, by kind, or by source", () => {
    expect(names(playedRows(played, "order", true, "newest"))).toEqual([
      "b",
      "a",
    ]);
    expect(names(playedRows(played, "listening", true, "newest"))).toEqual([
      "b",
    ]);
    expect(names(playedRows(played, "grouped", true, "newest"))).toEqual([
      "c",
      "d",
    ]);
  });

  it("splits a longer range's sources, which has no order of play", () => {
    expect(names(playedRows(played, "watching", false, "newest"))).toEqual([
      "d",
    ]);
    expect(playedViews(false).map(([v]) => v)).not.toContain("order");
  });
});
