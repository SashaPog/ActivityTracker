import { describe, expect, it } from "vitest";
import type { Live } from "../api";
import type { DashboardStats } from "./live";
import { withLive } from "./withLive";
import file from "./live.totals.json";

/** Written by the Rust tests (`commands/same_totals.rs`). */
interface Case {
  name: string;
  stats: DashboardStats;
  live: Live | null;
  expected: {
    active_ms: number;
    passive_ms: number;
    afk_ms: number;
    pending_ms: number;
    used_ms: number;
    browser_ms: number;
    games_ms: number;
    apps_ms: number;
  };
  site_in_front: [string, number] | null;
}

const cases = file as unknown as Case[];

describe("the totals of the tray, popup and overlay", () => {
  it.each(cases)("$name", ({ stats, live, expected }) => {
    const { summary, blocks } = withLive(stats, live);
    expect({
      active_ms: summary.active_ms,
      passive_ms: summary.passive_ms,
      afk_ms: summary.afk_ms,
      pending_ms: summary.pending_ms,
      used_ms: summary.used_ms,
      browser_ms: blocks.browser.used_ms,
      games_ms: blocks.games.used_ms,
      apps_ms: blocks.apps.used_ms,
    }).toEqual(expected);
  });

  it("the site in front, which has a row once some of its time is saved", () => {
    const rows = cases.flatMap(({ stats, live, site_in_front }) => {
      const { sites, currentSite } = withLive(stats, live);
      const row = sites?.entries.find(
        (e) => e.key.type === "site" && e.key.domain === currentSite,
      );
      return row ? [{ row, expected: site_in_front }] : [];
    });
    expect(rows).toHaveLength(1);
    for (const { row, expected } of rows) {
      expect(row.key).toEqual({ type: "site", domain: expected?.[0] });
      expect(row.used_ms).toBe(expected?.[1]);
    }
  });
});
