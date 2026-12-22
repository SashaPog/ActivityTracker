// @vitest-environment jsdom
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Live, ModuleInfo } from "../api";
import { Dashboard } from "./Dashboard";
import type { ShownStats } from "./live";

const mocks = vi.hoisted(() => ({
  modules: { current: [] as ModuleInfo[] },
  hook: vi.fn(),
  settingsGet: vi.fn(),
  liveSetDetail: vi.fn(),
}));

vi.mock("../shell/ModulesContext", () => ({
  useModules: () => ({ modules: mocks.modules.current, setModules: vi.fn() }),
}));
vi.mock("./useDashboardStats", () => ({
  TOP_SITES: 4,
  useDashboardStats: mocks.hook,
}));
vi.mock("../api", async (importActual) => ({
  ...(await importActual<typeof import("../api")>()),
  settingsGet: mocks.settingsGet,
  liveSetDetail: mocks.liveSetDetail,
  statsDetail: () => new Promise(() => undefined),
}));

const MIN = 60_000;
const range = { from_ms: 0, to_ms: 24 * 60 * MIN };
const times = (ms: number) => ({
  active_ms: ms,
  passive_ms: 0,
  afk_ms: 0,
  used_ms: ms,
  pending_ms: 0,
});

function shown(overrides: Partial<ShownStats> = {}): ShownStats {
  return {
    summary: {
      range,
      active_ms: 90 * MIN,
      passive_ms: 0,
      afk_ms: 0,
      away_ms: 30 * MIN,
      desktop_ms: 0,
      used_ms: 90 * MIN,
      pending_ms: 0,
    },
    blocks: {
      browser: times(60 * MIN),
      games: times(0),
      apps: times(30 * MIN),
    },
    strips: [],
    sites: { range, entries: [], total: 0 },
    background: { range, watch_ms: 0, audio_ms: 0 },
    ...overrides,
  };
}

function hookReturns(
  stats: ShownStats | null,
  extra: { live?: Live | null; error?: string | null } = {},
) {
  mocks.hook.mockReturnValue({
    stats,
    live: extra.live ?? null,
    error: extra.error ?? null,
    query: null,
  });
}

/** Text without the no-break spaces of the durations. */
const text = (e: HTMLElement) => e.textContent.replace(/[\u00a0\u202f]/g, " ");

const show = (props: Partial<Parameters<typeof Dashboard>[0]> = {}) =>
  render(
    <Dashboard
      kind="day"
      day="2026-12-09"
      isCurrent
      level="compact"
      {...props}
    />,
  );

beforeEach(() => {
  mocks.modules.current = [];
  mocks.settingsGet.mockResolvedValue({ "dashboard.show_seconds": true });
  mocks.liveSetDetail.mockResolvedValue(undefined);
});
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

describe("Dashboard", () => {
  it("shows nothing but the bar while there are no stats", () => {
    hookReturns(null);
    show();
    expect(screen.queryByLabelText("Summary")).toBeNull();
  });

  it("shows the summary, the three blocks and the away time", async () => {
    hookReturns(shown());
    show();
    const summary = await screen.findByLabelText("Summary");
    expect(text(summary)).toContain("Used today");
    expect(text(summary)).toContain("1 h 30 min 0 s");
    expect(text(summary)).toContain("Away 30 min 0 s, not counted");
    const blocks = screen.getByLabelText("Blocks");
    for (const name of ["Browser", "Games", "Apps"]) {
      expect(text(blocks)).toContain(name);
    }
  });

  it('says "Used", not "Used today", for another day', () => {
    hookReturns(shown());
    show({ isCurrent: false });
    expect(text(screen.getByLabelText("Summary"))).toContain("Used");
    expect(text(screen.getByLabelText("Summary"))).not.toContain("today");
  });

  it("shows the error the hook reports", () => {
    hookReturns(shown(), { error: "db is busy" });
    show();
    expect(screen.getByText("db is busy")).toBeTruthy();
  });

  it("hints at the extension while the Browser block has no sites", () => {
    hookReturns(shown());
    show();
    expect(
      screen.getByText(/Sites show here with the browser extension/),
    ).toBeTruthy();
  });

  it("shows the background card only when something played", () => {
    hookReturns(shown());
    const { unmount } = show();
    expect(screen.queryByLabelText("Background")).toBeNull();
    unmount();
    hookReturns(
      shown({ background: { range, watch_ms: 5 * MIN, audio_ms: 0 } }),
    );
    show();
    expect(text(screen.getByLabelText("Background"))).toContain("5 min 0 s");
  });

  it("drops the seconds when the setting says so", async () => {
    mocks.settingsGet.mockResolvedValue({ "dashboard.show_seconds": false });
    const stats = shown();
    stats.summary.used_ms = 90 * MIN + 20_000;
    hookReturns(stats);
    show();
    await waitFor(() => {
      expect(text(screen.getByLabelText("Summary"))).not.toContain("20 s");
    });
  });

  it("tells Rust to count pages only while Detailed is shown", async () => {
    hookReturns(shown());
    const { rerender, unmount } = show();
    await waitFor(() => {
      expect(mocks.liveSetDetail).toHaveBeenLastCalledWith(false);
    });
    rerender(
      <Dashboard kind="day" day="2026-12-09" isCurrent level="detailed" />,
    );
    await waitFor(() => {
      expect(mocks.liveSetDetail).toHaveBeenLastCalledWith(true);
    });
    unmount();
    expect(mocks.liveSetDetail).toHaveBeenLastCalledWith(false);
  });

  it("shows the Now bar only for a range that holds today", () => {
    const live: Live = {
      settled_ms: 0,
      now_ms: 5000,
      days: [],
      now: {
        label: { type: "app", name: "Code" },
        state: "active",
        since_ms: 0,
        pending_ms: null,
        site: null,
      } as unknown as Live["now"],
    };
    hookReturns(shown(), { live });
    const { unmount } = show();
    expect(text(screen.getByLabelText("Now"))).toContain("Code");
    unmount();
    show({ isCurrent: false });
    expect(screen.queryByLabelText("Now")).toBeNull();
  });

  describe("with a module switched off", () => {
    const off = (key: string): ModuleInfo => ({
      key,
      name: key,
      chosen: false,
      in_effect: false,
      blocked_by: null,
    });

    it("drops the card of a module that is off while it holds no time", () => {
      mocks.modules.current = [off("browser"), off("background")];
      const stats = shown();
      stats.blocks.browser = times(0);
      hookReturns(stats);
      show();
      const blocks = text(screen.getByLabelText("Blocks"));
      expect(blocks).not.toContain("Browser");
      expect(blocks).toContain("Apps");
    });

    it("keeps its card while the range still holds its old time", () => {
      mocks.modules.current = [off("browser"), off("background")];
      hookReturns(shown({ background: { range, watch_ms: MIN, audio_ms: 0 } }));
      show();
      expect(text(screen.getByLabelText("Blocks"))).toContain("Browser");
      expect(screen.getByLabelText("Background")).toBeTruthy();
    });

    it("brings the card back when the module is on again", () => {
      mocks.modules.current = [off("browser")];
      const stats = shown();
      stats.blocks.browser = times(0);
      hookReturns(stats);
      const { unmount } = show();
      expect(text(screen.getByLabelText("Blocks"))).not.toContain("Browser");
      unmount();
      mocks.modules.current = [{ ...off("browser"), in_effect: true }];
      show();
      expect(text(screen.getByLabelText("Blocks"))).toContain("Browser");
    });
  });
});
