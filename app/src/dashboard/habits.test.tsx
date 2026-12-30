// @vitest-environment jsdom
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { DashboardViewProvider } from "./DashboardView";
import { FocusCard } from "./FocusCard";
import { GameSessions } from "./GameSessions";
import { HeatmapCard } from "./HeatmapCard";

const mocks = vi.hoisted(() => ({
  statsFocus: vi.fn(),
  statsGameSessions: vi.fn(),
  statsHeatmap: vi.fn(),
}));
vi.mock("../api", async (importActual) => ({
  ...(await importActual<typeof import("../api")>()),
  ...mocks,
}));
afterEach(cleanup);

const view = {
  kind: "day" as const,
  day: "2026-12-09",
  isToday: false,
  isCurrent: true,
  seconds: true,
  detailed: true,
};
const run = { start_ms: 0, end_ms: 1_800_000, name: "Stardew Valley" };

describe("Detailed cards", () => {
  it("lists a day's focus and game sessions, and no heatmap", async () => {
    mocks.statsFocus.mockResolvedValue({
      sessions: [{ ...run, name: "Programming", color: null }],
      average_ms: 1_800_000,
      longest_ms: 1_800_000,
      days: [],
    });
    mocks.statsGameSessions.mockResolvedValue({
      sessions: [{ run, active_ms: 1_200_000, passive_ms: 0, afk_ms: 600_000 }],
    });
    render(
      <DashboardViewProvider value={view}>
        <FocusCard />
        <GameSessions name="Stardew Valley" />
        <HeatmapCard />
      </DashboardViewProvider>,
    );
    await screen.findByText("Programming");
    const table = await screen.findByRole("table", {
      name: "Sessions of Stardew Valley",
    });
    expect(table.textContent).toMatch(/20\smin.*10\smin.*30\smin/);
    expect(mocks.statsHeatmap).not.toHaveBeenCalled();
  });
});
