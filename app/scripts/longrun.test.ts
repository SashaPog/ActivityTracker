import { describe, expect, it } from "vitest";
import {
  checkRows,
  cpuSpent,
  logProblems,
  summarize,
} from "./longrun-report.mjs";

const row = (start_ms: number, end_ms: number, layer = "main") => ({
  layer,
  state: "active",
  start_ms,
  end_ms,
});

describe("long run report", () => {
  it("finds overlaps within a layer and long holes in main", () => {
    const report = checkRows([
      row(200_000, 300_000),
      row(0, 100_000),
      row(90_000, 120_000),
      row(0, 400_000, "bg_audio"),
    ]);
    expect(report.overlaps).toEqual([row(90_000, 120_000)]);
    expect(report.holes).toEqual([{ from: 120_000, to: 200_000 }]);
    expect(report.stateMs).toEqual({ active: 230_000 });
  });

  it("keeps the warnings and errors since the start", () => {
    const log = [
      "2026-12-09T01:00:00.000+02:00  WARN old",
      "2026-12-09T03:00:00.000+02:00  INFO fine",
      "2026-12-09T03:00:01.000+02:00 ERROR new",
    ].join("\n");
    expect(logProblems(log, "2026-12-09T02:00:00+02:00")).toEqual([
      "2026-12-09T03:00:01.000+02:00 ERROR new",
    ]);
  });

  it("keeps the tray apart from open windows", () => {
    const sample = (mb: number, processes: number) => ({
      mb,
      cpu: 1,
      own: 0.5,
      processes,
    });
    const out = summarize([sample(4, 1), sample(6, 1), sample(100, 7)]);
    expect(out.map((g) => [g.name, g.minutes, g.mbMax])).toEqual([
      ["tray only", 2, 6],
      ["with windows", 1, 100],
    ]);
  });
});

describe("cpuSpent", () => {
  it("never goes down when a child process ends", () => {
    expect(cpuSpent({ "1": 100, "2": 900 }, { "1": 130 })).toBe(30);
    // One that started counts from its start.
    expect(cpuSpent({ "1": 100 }, { "1": 100, "3": 40 })).toBe(40);
  });
});
