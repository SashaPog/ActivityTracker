// @vitest-environment jsdom
import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import {
  afterEach,
  beforeEach,
  describe,
  expect,
  it,
  vi,
  type Mock,
} from "vitest";
import type { Live, LiveTotals, ModuleInfo, TopEntry } from "../api";
import { ApiError } from "../api";
import { Dashboard } from "./Dashboard";

const MIN = 60_000;
const DAY_MS = 24 * 60 * MIN;
const range = { from_ms: 0, to_ms: DAY_MS };
const times = (ms: number) => ({
  active_ms: ms,
  passive_ms: 0,
  afk_ms: 0,
  used_ms: ms,
});

/** What the database answers; a test changes it before it renders. */
interface Db {
  summary: unknown;
  blocks: unknown;
  top: unknown;
  background: unknown;
  strips: unknown[];
  rail: unknown;
  days: unknown;
  fail: Error | null;
  settings: Record<string, boolean | string | string[]>;
  modules: ModuleInfo[];
  sendLive: null | ((l: unknown) => void);
  detailFlag: Mock<(on: boolean) => void>;
  blockRenders: string[];
  saved: unknown[];
  /** An api function that answers with what `value` gives, or fails. */
  answer: <T>(value: () => T) => Mock<() => Promise<T>>;
}
const db = vi.hoisted((): Db => {
  const state: Db = {
    summary: null,
    blocks: null,
    top: null,
    background: null,
    strips: [],
    rail: null,
    days: null,
    fail: null,
    settings: {
      "dashboard.one_row": [],
      "dashboard.hidden": [],
      "dashboard.order": [],
      "dashboard.show_seconds": true,
      "ui.layout": "classic",
    },
    modules: [],
    sendLive: null,
    detailFlag: vi.fn(),
    blockRenders: [],
    saved: [],
    answer: (value) =>
      vi.fn(() =>
        state.fail ? Promise.reject(state.fail) : Promise.resolve(value()),
      ),
  };
  return state;
});

vi.mock("../api", async (importActual) => ({
  ...(await importActual<typeof import("../api")>()),
  statsSummary: db.answer(() => db.summary),
  statsBlocks: db.answer(() => db.blocks),
  statsTop: db.answer(() => db.top),
  settingsSet: (changes: unknown) => {
    db.saved.push(changes);
    return Promise.resolve();
  },
  statsStrips: db.answer(() => ({ range, days: db.strips })),
  statsRail: db.answer(() => db.rail),
  statsDays: db.answer(() => db.days),
  statsBackground: db.answer(() => db.background),
  statsBlockDetail: () => new Promise(() => undefined),
  settingsGet: () => Promise.resolve(db.settings),
  liveSetDetail: (on: boolean) => {
    db.detailFlag(on);
    return Promise.resolve();
  },
  liveNow: () => Promise.resolve(null),
  onLive: (cb: (l: unknown) => void) => {
    db.sendLive = cb;
    return Promise.resolve(() => undefined);
  },
}));
vi.mock("../shell/ModulesContext", () => ({
  useModules: () => ({ modules: db.modules, setModules: vi.fn() }),
}));
// The chart is canvas: not drawn here.
vi.mock("./useStripChart", () => ({
  useStripChart: () => ({ current: null }),
}));
/** Counts how often each block card is drawn. */
vi.mock("./BlockView", async (importActual) => {
  const real = await importActual<typeof import("./BlockView")>();
  return {
    BlockView: (p: Parameters<typeof real.BlockView>[0]) => {
      db.blockRenders.push(p.title);
      return real.BlockView(p);
    },
  };
});

const drawn = (title: string) =>
  db.blockRenders.filter((t) => t === title).length;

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

const noSites: TopEntry[] = [];

beforeEach(() => {
  db.summary = {
    range,
    active_ms: 90 * MIN,
    passive_ms: 0,
    afk_ms: 0,
    away_ms: 30 * MIN,
    desktop_ms: 0,
    used_ms: 90 * MIN,
  };
  db.blocks = {
    range,
    browser: times(60 * MIN),
    games: times(0),
    apps: times(30 * MIN),
  };
  db.top = { range, entries: noSites, total: 0 };
  db.background = { range, watch_ms: 0, audio_ms: 0 };
  db.strips = [];
  db.rail = { range, stretches: [], background: [] };
  db.days = { range, days: [] };
  db.fail = null;
  db.settings = {
    "dashboard.one_row": [],
    "dashboard.hidden": [],
    "dashboard.order": [],
    "dashboard.show_seconds": true,
    "ui.layout": "classic",
  };
  db.modules = [];
  db.sendLive = null;
  db.blockRenders = [];
  db.saved = [];
});
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

describe("Dashboard", () => {
  it("shows the summary, the three blocks and the away time", async () => {
    show();
    const summary = await screen.findByLabelText("Summary");
    expect(text(summary)).toContain("At the PC today");
    expect(text(summary)).toContain("1 h 30 min 0 s");
    expect(text(summary)).toContain("Not counted: 30 min 0 s");
    const blocks = await screen.findByLabelText("Blocks");
    await waitFor(() => {
      for (const name of ["Browser", "Games", "Apps"]) {
        expect(text(blocks)).toContain(name);
      }
    });
  });

  it('says "this day", not "today", for another day', async () => {
    show({ isCurrent: false });
    const summary = await screen.findByLabelText("Summary");
    expect(text(summary)).toContain("At the PC this day");
    expect(text(summary)).not.toContain("today");
  });

  it("shows the error of a query that failed", async () => {
    db.fail = new ApiError("unknown", "db is busy");
    show();
    expect((await screen.findAllByText("db is busy")).length).toBeGreaterThan(
      0,
    );
  });

  it("hints at the extension while the Browser block has no sites", async () => {
    show();
    expect(
      await screen.findByText(/Sites show here with the browser extension/),
    ).toBeTruthy();
  });

  it("shows the background card of a module that is on, also with 0", async () => {
    show();
    expect(text(await screen.findByLabelText("Background"))).toContain(
      "Nothing played yet today",
    );
  });

  it("shows no strips for a month, not even the last range's", async () => {
    db.strips = [{ day: "2026-12-09", range, bars: [] }];
    const { rerender } = show({ kind: "week" });
    await screen.findByLabelText("Summary");
    expect(await screen.findByLabelText("Week timeline")).toBeTruthy();
    rerender(
      <Dashboard kind="month" day="2026-12-09" isCurrent level="compact" />,
    );
    await waitFor(() => {
      expect(screen.queryByLabelText("Week timeline")).toBeNull();
    });
  });

  it("drops the seconds when the setting says so", async () => {
    db.settings = { ...db.settings, "dashboard.show_seconds": false };
    (db.summary as { used_ms: number }).used_ms = 90 * MIN + 20_000;
    show();
    await waitFor(() => {
      const summary = screen.getByLabelText("Summary");
      expect(text(summary)).toContain("1 h 30 min");
      expect(text(summary)).not.toContain("20 s");
    });
  });

  it("tells Rust to count pages only while Detailed is shown", async () => {
    const { rerender, unmount } = show();
    await waitFor(() => {
      expect(db.detailFlag).toHaveBeenLastCalledWith(false);
    });
    rerender(
      <Dashboard kind="day" day="2026-12-09" isCurrent level="detailed" />,
    );
    await waitFor(() => {
      expect(db.detailFlag).toHaveBeenLastCalledWith(true);
    });
    unmount();
    expect(db.detailFlag).toHaveBeenLastCalledWith(false);
  });

  it("asks for no day strips in a month", async () => {
    const { statsStrips } = await import("../api");
    show({ kind: "month" });
    await screen.findByLabelText("Summary");
    expect(statsStrips).not.toHaveBeenCalled();
  });
});

describe("The parts of the dashboard (DS.2.2)", () => {
  const entry = (id: string, name: string, ms: number): TopEntry => ({
    id,
    key: { type: "app", id: Number(id.slice(4)) },
    name,
    exe_name: null,
    ...times(ms),
  });
  const four = [
    entry("app:1", "Editor", 50 * MIN),
    entry("app:2", "Chat", 20 * MIN),
    entry("app:3", "Mail", 10 * MIN),
    entry("app:4", "Notes", 5 * MIN),
  ];

  it("lists the top 3 in every block, with what is left out", async () => {
    const some = times(30 * MIN);
    db.blocks = { range, browser: some, games: some, apps: some };
    db.top = { range, entries: four, total: 4 };
    show();
    const blocks = await screen.findByLabelText("Blocks");
    await waitFor(() => {
      expect(text(blocks)).toContain("+ 1 more apps");
    });
    expect(text(blocks)).toContain("+ 1 more games");
    expect(text(blocks)).toContain("+ 1 more sites");
    expect(text(blocks)).not.toContain("Notes");
  });

  it("names what most of the time went to, above the states", async () => {
    db.top = { range, entries: four, total: 4 };
    show();
    const summary = await screen.findByLabelText("Summary");
    await waitFor(() => {
      expect(text(summary)).toContain("Most of it: Editor, 50 min 0 s");
    });
    const rows = [...summary.querySelectorAll("tr")].map((r) => text(r));
    expect(rows).toEqual([
      "Activeyou typed or used the mouse1 h 30 min 0 s100%",
      "Passivea video or a call, hands off0 s0%",
      "AFKleft open, nobody there0 s0%",
    ]);
  });

  it("names on the Now bar what plays in the background", async () => {
    show();
    const live = liveWith({ active_ms: 1000 });
    if (live.now) {
      live.now.playing = [
        { watched: false, label: { type: "app", name: "Spotify" }, site: null },
      ];
    }
    await screen.findByLabelText("Summary");
    await act(async () => {
      db.sendLive?.(live);
      await Promise.resolve();
    });
    expect(await screen.findByLabelText("Sound only Spotify")).toBeTruthy();
  });
});

describe("Ledger and Classic (DS.2.3)", () => {
  const ledger = () => {
    db.settings = { ...db.settings, "ui.layout": "ledger" };
    db.strips = [{ day: "2026-12-09", range, bars: [] }];
    db.rail = {
      range,
      background: [],
      stretches: [
        {
          start_ms: 60 * MIN,
          end_ms: 150 * MIN,
          items: [
            {
              id: "app:1",
              key: { type: "app", id: 1 },
              name: "Editor",
              used_ms: 90 * MIN,
            },
          ],
        },
      ],
    };
  };

  it("show the same totals", async () => {
    const totals = async () => {
      await screen.findByLabelText("Summary");
      await waitFor(() => {
        expect(text(screen.getByLabelText("Blocks"))).toContain("Apps");
        // The hint of an empty Browser block waits for the extension's status.
        expect(text(screen.getByLabelText("Blocks"))).toContain(
          "Sites show here",
        );
      });
      const blocks = screen.getByLabelText("Blocks").children;
      return [
        text(screen.getByLabelText("Summary")),
        ...[...blocks].map((b) => text(b as HTMLElement)).sort(),
      ];
    };
    const classic = show();
    const first = await totals();
    classic.unmount();
    ledger();
    show();
    expect(await totals()).toEqual(first);
    expect(screen.queryByLabelText("Day timeline")).toBeNull();
  });

  it("opens what a stretch of the rail held", async () => {
    ledger();
    show();
    const note = await screen.findByRole("button", { name: /Editor/ });
    expect(screen.queryByLabelText("Stretch")).toBeNull();
    fireEvent.click(note);
    expect(text(await screen.findByLabelText("Stretch"))).toContain(
      "Editor1 h 30 min 0 s",
    );
    fireEvent.click(screen.getByLabelText("Close"));
    expect(screen.queryByLabelText("Stretch")).toBeNull();
  });

  it("lists the days of a week, and a click opens one", async () => {
    ledger();
    const day = (d: string, ms: number) => ({ day: d, range, ...times(ms) });
    db.days = {
      range,
      days: [
        day("2026-12-07", 60 * MIN),
        day("2026-12-08", 0),
        day("2026-12-10", 0),
      ],
    };
    const opened: string[] = [];
    show({
      kind: "week",
      today: "2026-12-09",
      onOpenDay: (d) => opened.push(d),
    });
    const rail = await screen.findByLabelText("Days");
    await waitFor(() => {
      expect(rail.querySelectorAll("li")).toHaveLength(2);
    });
    expect(text(rail)).toContain("no data");
    fireEvent.click(screen.getByRole("button", { name: /Mon/ }));
    expect(opened).toEqual(["2026-12-07"]);
  });
});

describe("Calm mode (DS.2.4)", () => {
  it("marks the page when on", async () => {
    db.settings = { ...db.settings, "ui.calm": true };
    show();
    const summary = await screen.findByLabelText("Summary");
    expect(summary.closest(".dash")?.hasAttribute("data-calm")).toBe(true);
  });

  it("can be off", async () => {
    db.settings = { ...db.settings, "ui.calm": false };
    show();
    const summary = await screen.findByLabelText("Summary");
    expect(summary.closest(".dash")?.hasAttribute("data-calm")).toBe(false);
  });
});

const liveWith = (apps: Partial<LiveTotals>): Live => {
  const zero: LiveTotals = {
    active_ms: 0,
    passive_ms: 0,
    afk_ms: 0,
    pending_ms: 0,
    away_ms: 0,
    desktop_ms: 0,
  };
  const totals = { ...zero, ...apps };
  return {
    settled_ms: 10 * MIN,
    now_ms: 10 * MIN + 5000,
    days: [
      {
        day: "2026-12-09",
        range,
        summary: totals,
        blocks: { browser: zero, games: zero, apps: totals },
        background: { watch_ms: 0, audio_ms: 0 },
        bars: [],
        pieces: [],
        rows: [],
        children: [],
      },
    ],
    now: {
      label: { type: "app", name: "Code" },
      state: "active",
      since_ms: 0,
      pending_since_ms: null,
      site: null,
      playing: [],
    } as unknown as Live["now"],
    trouble: null,
  };
};

describe("Dashboard and the live time", () => {
  const tick = async (apps: Partial<LiveTotals>) => {
    await act(async () => {
      db.sendLive?.(liveWith(apps));
      await Promise.resolve();
    });
  };

  it("shows the Now bar only for a range that holds today", async () => {
    const { unmount } = show();
    await tick({ active_ms: 1000 });
    expect(text(await screen.findByLabelText("Now"))).toContain("Code");
    unmount();
    show({ isCurrent: false });
    await tick({ active_ms: 1000 });
    expect(screen.queryByLabelText("Now")).toBeNull();
  });

  it("adds the live time to the summary and the block it belongs to", async () => {
    show();
    await screen.findByLabelText("Summary");
    await tick({ active_ms: 4000 });
    await waitFor(() => {
      expect(text(screen.getByLabelText("Summary"))).toContain(
        "1 h 30 min 4 s",
      );
    });
  });

  it("draws only the cards whose time changed on a tick", async () => {
    show();
    await screen.findByLabelText("Summary");
    await tick({ active_ms: 1000 });
    await waitFor(() => {
      expect(text(screen.getByLabelText("Summary"))).toContain(
        "1 h 30 min 1 s",
      );
    });
    const before = {
      Apps: drawn("Apps"),
      Games: drawn("Games"),
      Browser: drawn("Browser"),
    };
    await tick({ active_ms: 2000 });
    await tick({ active_ms: 3000 });
    await waitFor(() => {
      expect(text(screen.getByLabelText("Summary"))).toContain(
        "1 h 30 min 3 s",
      );
    });
    // Apps ticked twice; Games and Browser rest.
    expect(drawn("Apps")).toBe(before.Apps + 2);
    expect(drawn("Games")).toBe(before.Games);
    expect(drawn("Browser")).toBe(before.Browser);
  });

  it("does not draw anything again for an event that changes nothing", async () => {
    show();
    await screen.findByLabelText("Summary");
    await tick({ active_ms: 1000 });
    await waitFor(() => {
      expect(drawn("Apps")).toBeGreaterThan(0);
    });
    const before = db.blockRenders.length;
    await tick({ active_ms: 1000 });
    await tick({ active_ms: 1000 });
    expect(db.blockRenders.length).toBe(before);
  });
});

describe("Dashboard with a module switched off", () => {
  const off = (key: string): ModuleInfo => ({
    key,
    name: key,
    chosen: false,
    in_effect: false,
    blocked_by: null,
  });

  it("drops the card of a module that is off while it holds no time", async () => {
    db.modules = [off("browser"), off("background")];
    db.blocks = {
      range,
      browser: times(0),
      games: times(0),
      apps: times(30 * MIN),
    };
    show();
    const blocks = await screen.findByLabelText("Blocks");
    await waitFor(() => {
      expect(text(blocks)).toContain("Apps");
    });
    expect(text(blocks)).not.toContain("Browser");
  });

  it("keeps its card while the range still holds its old time", async () => {
    db.modules = [off("browser"), off("background")];
    db.background = { range, watch_ms: MIN, audio_ms: 0 };
    show();
    await waitFor(() => {
      expect(text(screen.getByLabelText("Blocks"))).toContain("Browser");
    });
    expect(await screen.findByLabelText("Background")).toBeTruthy();
  });

  it("drops the background card of a module that is off while it holds no time", async () => {
    db.modules = [off("background")];
    show();
    await screen.findByLabelText("Blocks");
    await waitFor(() => {
      expect(text(screen.getByLabelText("Blocks"))).toContain("Apps");
    });
    expect(screen.queryByLabelText("Background")).toBeNull();
  });

  it("brings the card back when the module is on again", async () => {
    db.modules = [off("browser")];
    db.blocks = {
      range,
      browser: times(0),
      games: times(0),
      apps: times(30 * MIN),
    };
    const { unmount } = show();
    await screen.findByLabelText("Blocks");
    await waitFor(() => {
      expect(text(screen.getByLabelText("Blocks"))).toContain("Apps");
    });
    expect(text(screen.getByLabelText("Blocks"))).not.toContain("Browser");
    unmount();
    db.modules = [{ ...off("browser"), in_effect: true }];
    show();
    await waitFor(() => {
      expect(text(screen.getByLabelText("Blocks"))).toContain("Browser");
    });
  });
});

describe("The user's own dashboard (P.3)", () => {
  const titles = () =>
    ["Browser", "Games", "Apps"]
      .map((name) => screen.queryByRole("heading", { name }))
      .filter((h) => h !== null)
      .sort((a, b) =>
        a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING
          ? -1
          : 1,
      )
      .map((h) => h.textContent);

  it("leaves out a hidden block and follows the order", async () => {
    db.settings = {
      ...db.settings,
      "dashboard.hidden": ["browser"],
      "dashboard.order": ["apps", "games"],
    };
    show();
    await screen.findByRole("heading", { name: "Apps" });
    expect(titles()).toEqual(["Apps", "Games"]);
  });

  it("counts only active time in the big number when told to", async () => {
    db.settings = { ...db.settings, "dashboard.block_number": "active" };
    show();
    // Browser and Apps; Games has no time and says so.
    expect(await screen.findAllByText(/^Active, of .+ used$/)).toHaveLength(2);
  });
});
