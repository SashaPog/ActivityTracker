import { describe, expect, it } from "vitest";
import type { ReportRow, ReportSession } from "../../api";
import { byGame } from "./playedGames";

const session = (name: string, start_ms: number): ReportSession => ({
  name,
  start_ms,
  end_ms: start_ms + 100,
  time: { used_ms: 100, active_ms: 70, passive_ms: 20, afk_ms: 10 },
});

const game = (name: string, ms: number): ReportRow => ({
  name,
  ms,
  before_ms: 0,
  color: null,
  kind: null,
});

describe("byGame", () => {
  it("groups the sessions under their games, the most used first", () => {
    const got = byGame(
      [session("Hades", 1), session("Celeste", 2), session("Hades", 3)],
      [game("Celeste", 900), game("Hades", 200)],
    );
    expect(got.map((g) => [g.name, g.ms, g.sessions.length])).toEqual([
      ["Celeste", 900, 1],
      ["Hades", 200, 2],
    ]);
    expect(got[1]?.sessions[0]).toEqual({
      run: { name: "Hades", start_ms: 1, end_ms: 101, color: null },
      active_ms: 70,
      passive_ms: 20,
      afk_ms: 10,
    });
  });

  it("puts a game past the block's top last, without a total", () => {
    const got = byGame(
      [session("Tetris", 1), session("Celeste", 2)],
      [game("Celeste", 900)],
    );
    expect(got.map((g) => [g.name, g.ms])).toEqual([
      ["Celeste", 900],
      ["Tetris", null],
    ]);
  });
});
