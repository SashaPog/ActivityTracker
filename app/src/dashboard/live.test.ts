import { describe, expect, it } from "vitest";
import type {
  Blocks,
  Detail,
  Live,
  LiveDay,
  LiveChild,
  LiveRow,
  LiveTotals,
  Summary,
  Top,
  TopEntry,
  TopKey,
} from "../api";
import {
  detailWithLive,
  fitsUntil,
  nowRow,
  topWithLive,
  nowText,
  queryUntil,
  type DashboardStats,
} from "./live";
import { withLive } from "./withLive";

/** A stored result and the `untilMs` it was cut at (`null`: not cut). */
interface Queried {
  stats: DashboardStats;
  untilMs: number | null;
}

const fits = (q: Queried, live: Live | null) =>
  fitsUntil(q.untilMs, q.stats.summary.range.to_ms, live);

const SEC = 1000;
const MIN = 60 * SEC;
const HOUR = 60 * MIN;
const D = Date.UTC(2026, 11, 9, 2); // Dec 9, 04:00 at UTC+2
const DAY = { from_ms: D, to_ms: D + 24 * HOUR };

const zero: LiveTotals = {
  active_ms: 0,
  passive_ms: 0,
  afk_ms: 0,
  pending_ms: 0,
  away_ms: 0,
  desktop_ms: 0,
};

/** Stored stats: `active`/`afk` ms in the Apps block. */
function stored(active: number, afk = 0, range = DAY): DashboardStats {
  const summary: Summary = {
    range,
    active_ms: active,
    passive_ms: 0,
    afk_ms: afk,
    away_ms: 0,
    desktop_ms: 0,
    used_ms: active + afk,
  };
  const none = { active_ms: 0, passive_ms: 0, afk_ms: 0, used_ms: 0 };
  const blocks: Blocks = {
    range,
    browser: none,
    games: none,
    apps: {
      active_ms: active,
      passive_ms: 0,
      afk_ms: afk,
      used_ms: active + afk,
    },
  };
  return {
    summary,
    blocks,
    strips: [{ day: "2026-12-09", range, bars: [] }],
  };
}

/** A live update for Dec 9 with `t` in the summary and the Apps block. */
function live(settled: number, now: number, t: Partial<LiveTotals>): Live {
  const totals = { ...zero, ...t };
  const day: LiveDay = {
    day: "2026-12-09",
    range: DAY,
    summary: totals,
    blocks: { browser: zero, games: zero, apps: totals },
    background: { watch_ms: 0, audio_ms: 0 },
    bars: [{ start_ms: settled, end_ms: now, state: "active" }],
    pieces: [],
    rows: [],
    children: [],
  };
  return {
    settled_ms: settled,
    now_ms: now,
    days: [day],
    now: null,
    trouble: null,
  };
}

const used = (q: Queried, l: Live) => withLive(q.stats, l).summary.used_ms;

describe("withLive", () => {
  it("adds live time after the settled point to the stored time", () => {
    const c1 = D + 2 * HOUR;
    const l = live(c1, c1 + 10 * SEC, {
      active_ms: 8 * SEC,
      pending_ms: 2 * SEC,
    });
    const shown = withLive(stored(2 * HOUR), l);
    expect(shown.summary.used_ms).toBe(2 * HOUR + 10 * SEC);
    expect(shown.summary.pending_ms).toBe(2 * SEC);
    const s = shown.summary;
    expect(s.active_ms + s.passive_ms + s.afk_ms + s.pending_ms).toBe(
      s.used_ms,
    );
    expect(shown.blocks.apps.used_ms).toBe(2 * HOUR + 10 * SEC);
    expect(shown.strips[0]?.bars).toHaveLength(1);
  });

  it("adds live background time, apart from used time", () => {
    const l = live(D + HOUR, D + HOUR + 7 * SEC, { pending_ms: 7 * SEC });
    for (const d of l.days) d.background = { watch_ms: 7 * SEC, audio_ms: SEC };
    const stats = stored(HOUR);
    stats.background = { range: DAY, watch_ms: 2 * MIN, audio_ms: 0 };
    const shown = withLive(stats, l);
    expect(shown.background?.watch_ms).toBe(2 * MIN + 7 * SEC);
    expect(shown.background?.audio_ms).toBe(SEC);
    expect(shown.summary.used_ms).toBe(HOUR + 7 * SEC);
  });

  it("shows used time equal to the sum of the blocks", () => {
    const stats = stored(2 * HOUR, 3 * MIN);
    stats.blocks.browser = {
      active_ms: 20 * MIN,
      passive_ms: 0,
      afk_ms: 0,
      used_ms: 20 * MIN,
    };
    stats.blocks.apps = {
      active_ms: 100 * MIN,
      passive_ms: 0,
      afk_ms: 3 * MIN,
      used_ms: 103 * MIN,
    };
    const l = live(D + 3 * HOUR, D + 3 * HOUR + 7 * SEC, {
      active_ms: 5 * SEC,
      pending_ms: 2 * SEC,
    });
    const shown = withLive(stats, l);
    const b = shown.blocks;
    expect(b.browser.used_ms + b.games.used_ms + b.apps.used_ms).toBe(
      shown.summary.used_ms,
    );
    // Only the block with the live time (Apps here) moved.
    expect(b.browser.used_ms).toBe(20 * MIN);
    expect(b.apps.used_ms).toBe(103 * MIN + 7 * SEC);
  });

  it("counts nothing twice across a flush", () => {
    const c1 = D + 2 * HOUR;
    // Before the flush: 2 h stored up to c1, 10 s live.
    const q1: Queried = { stats: stored(2 * HOUR), untilMs: c1 };
    const l1 = live(c1, c1 + 10 * SEC, { active_ms: 10 * SEC });
    expect(fits(q1, l1)).toBe(true);
    const before = used(q1, l1);
    // The flush stores those 10 s and moves the settled point.
    const c2 = c1 + 10 * SEC;
    const l2 = live(c2, c2 + SEC, { active_ms: SEC });
    // The old query no longer fits: the caller keeps the last result...
    expect(fits(q1, l2)).toBe(false);
    // ...until the re-query up to c2 returns.
    const q2: Queried = { stats: stored(2 * HOUR + 10 * SEC), untilMs: c2 };
    expect(fits(q2, l2)).toBe(true);
    expect(used(q2, l2) - before).toBe(SEC);
  });

  it("keeps used time steady when pending time turns into AFK", () => {
    const p = D + 3 * HOUR; // last input
    const q: Queried = { stats: stored(3 * HOUR), untilMs: p };
    const idle = live(p, p + 180 * SEC, { pending_ms: 180 * SEC });
    const before = withLive(q.stats, idle);
    // The crossing rewrites the pending time as AFK and stores it.
    const c = p + 180 * SEC;
    const q2: Queried = { stats: stored(3 * HOUR, 180 * SEC), untilMs: c };
    const after = withLive(q2.stats, live(c, c + SEC, { afk_ms: SEC }));
    expect(after.summary.used_ms - before.summary.used_ms).toBe(SEC);
    expect(before.summary.pending_ms).toBe(180 * SEC);
    expect(after.summary.pending_ms).toBe(0);
    expect(after.summary.afk_ms).toBe(181 * SEC);
  });

  it("adds live days only to ranges that contain them", () => {
    const week = { from_ms: D - 2 * 24 * HOUR, to_ms: D + 5 * 24 * HOUR };
    const stats = stored(HOUR, 0, week);
    const l = live(D + HOUR, D + HOUR + 5 * SEC, { active_ms: 5 * SEC });
    expect(withLive(stats, l).summary.used_ms).toBe(HOUR + 5 * SEC);
    const past = stored(HOUR, 0, { from_ms: D - 24 * HOUR, to_ms: D });
    expect(withLive(past, l).summary.used_ms).toBe(HOUR);
  });
});

describe("queryUntil and fits", () => {
  const l = live(D + HOUR, D + HOUR + SEC, { active_ms: SEC });

  it("cuts ranges that reach the settled point, not past ones", () => {
    expect(queryUntil(null, null)).toBeNull();
    expect(queryUntil(l.settled_ms, null)).toBe(D + HOUR);
    expect(queryUntil(l.settled_ms, D + 24 * HOUR)).toBe(D + HOUR);
    expect(queryUntil(l.settled_ms, D)).toBeNull(); // yesterday: not re-queried
  });

  it("an uncut query fits only without live data or for a past range", () => {
    expect(fits({ stats: stored(0), untilMs: null }, null)).toBe(true);
    expect(fits({ stats: stored(0), untilMs: null }, l)).toBe(false);
    const past = stored(0, 0, { from_ms: D - 24 * HOUR, to_ms: D });
    expect(fits({ stats: past, untilMs: null }, l)).toBe(true);
    expect(fits({ stats: stored(0), untilMs: D + HOUR }, null)).toBe(false);
  });
});

describe("nowText", () => {
  const base = live(D, D + 100 * SEC, {});

  it("names the app, its state and time", () => {
    const t = nowText({
      ...base,
      now: {
        label: { type: "app", name: "RustRover" },
        site: null,
        state: "active",
        since_ms: D,
        pending_since_ms: D + 60 * SEC,
        row: null,
        page: null,
        playing: [
          { watched: false, label: { type: "app", name: "Music" }, site: null },
          {
            watched: true,
            label: { type: "app", name: "Google Chrome" },
            site: "youtube.com",
          },
        ],
      },
    });
    expect(t).toEqual({
      label: "RustRover",
      site: null,
      state: "active",
      stateLabel: "Active",
      durationMs: 100 * SEC,
      playing: [
        { watched: false, name: "Music" },
        { watched: true, name: "youtube.com" },
      ],
    });
  });

  it("shows private, desktop and away without names", () => {
    const label = (l: NonNullable<Live["now"]>["label"]) =>
      nowText({
        ...base,
        now: {
          label: l,
          site: null,
          state: "active",
          since_ms: D,
          pending_since_ms: null,
          row: null,
          page: null,
          playing: [],
        },
      })?.label;
    expect(label({ type: "private" })).toBe("Private time");
    expect(label({ type: "desktop" })).toBe("Desktop");
    expect(label({ type: "away", reason: "lock" })).toBe("Locked");
    expect(label({ type: "alias", name: "Reading" })).toBe("Reading");
    expect(nowText(base)).toBeNull();
    expect(nowText(null)).toBeNull();
  });

  it("puts the site after a browser's name, never after other labels", () => {
    const site = (label: NonNullable<Live["now"]>["label"]) =>
      nowText({
        ...base,
        now: {
          label,
          site: "youtube.com",
          state: "active",
          since_ms: D,
          pending_since_ms: null,
          row: null,
          page: null,
          playing: [],
        },
      })?.site;
    expect(site({ type: "app", name: "Google Chrome" })).toBe("youtube.com");
    expect(site({ type: "private" })).toBeNull();
    expect(site({ type: "alias", name: "Reading" })).toBeNull();
  });
});

// --- Live seconds for sites (task 4.10) ---

function siteLive(
  settled: number,
  rows: LiveRow[],
  children: LiveChild[],
): Live {
  const l = live(settled, settled + 10 * SEC, { active_ms: 10 * SEC });
  return { ...l, days: l.days.map((d) => ({ ...d, rows, children })) };
}

/** A live row of the Browser block, all of it active. */
function liveRow(key: string, ms: number, current = false): LiveRow {
  return {
    block: "browser",
    key,
    used_ms: ms,
    active_ms: ms,
    afk_ms: 0,
    current,
  };
}

/** Live time of a page or title below `parent`. */
function liveChild(
  parent: string,
  name: { url?: string; title?: string },
  ms: number,
): LiveChild {
  return {
    block: "browser",
    parent,
    url: name.url ?? null,
    title: name.title ?? null,
    used_ms: ms,
  };
}

/** What Rust makes of a key (`TopKey::id`); fixtures only. */
function rowId(key: TopKey): string {
  switch (key.type) {
    case "app":
    case "alias":
      return `${key.type}:${String(key.id)}`;
    case "site":
      return `site:${key.domain}`;
    default:
      return key.type;
  }
}

function topEntry(key: TopKey, ms: number): TopEntry {
  return {
    id: rowId(key),
    key,
    name: null,
    exe_name: null,
    active_ms: ms,
    passive_ms: 0,
    afk_ms: 0,
    used_ms: ms,
  };
}

const siteTop = (yt: number, gh: number): Top => ({
  range: DAY,
  total: 3,
  entries: [
    topEntry({ type: "site", domain: "youtube.com" }, yt),
    topEntry({ type: "site", domain: "github.com" }, gh),
    topEntry({ type: "no_site" }, MIN),
  ],
});

describe("topWithLive", () => {
  const add = (top: Top, l: Live) => topWithLive(top, l, "browser");
  const youtube = (ms: number) => liveRow("site:youtube.com", ms, true);

  it("adds each entry's live time and marks the site in front", () => {
    const l = siteLive(
      D + HOUR,
      [
        youtube(7 * SEC),
        liveRow("site:github.com", 3 * SEC),
        liveRow("no_site", 2 * SEC),
        liveRow("site:unlisted.org", SEC),
      ],
      [],
    );
    const { top, current } = add(siteTop(10 * MIN, 5 * MIN), l);
    expect(top.entries.map((e) => e.used_ms)).toEqual([
      10 * MIN + 7 * SEC,
      5 * MIN + 3 * SEC,
      MIN + 2 * SEC,
    ]);
    expect(current).toBe("youtube.com");
  });

  it("splits the live time of an app or game by state (F.1.1)", () => {
    const top: Top = {
      range: DAY,
      total: 1,
      entries: [topEntry({ type: "app", id: 3 }, MIN)],
    };
    const row: LiveRow = {
      block: "games",
      key: "app:3",
      used_ms: 6 * SEC,
      active_ms: 3 * SEC,
      afk_ms: 2 * SEC,
      current: true,
    };
    const l = siteLive(D + HOUR, [row], []);
    expect(topWithLive(top, l, "games").top.entries[0]).toMatchObject({
      used_ms: MIN + 6 * SEC,
      active_ms: MIN + 3 * SEC,
      passive_ms: SEC,
      afk_ms: 2 * SEC,
    });
    // Another block's row of the same id is not this one's.
    expect(topWithLive(top, l, "apps").top.entries[0]?.used_ms).toBe(MIN);
  });

  it("counts nothing twice across a flush", () => {
    // Before the flush: 10 min stored up to c1, 7 s live after it.
    const c1 = D + HOUR;
    const before = add(
      siteTop(10 * MIN, 0),
      siteLive(c1, [youtube(7 * SEC)], []),
    );
    // The flush stored those 7 s; 1 s more is live.
    const c2 = c1 + 7 * SEC;
    const after = add(
      siteTop(10 * MIN + 7 * SEC, 0),
      siteLive(c2, [youtube(SEC)], []),
    );
    expect(after.top.entries[0]?.used_ms).toBe(
      (before.top.entries[0]?.used_ms ?? 0) + SEC,
    );
    // The old result never fits the new settled point.
    expect(fitsUntil(c1, DAY.to_ms, siteLive(c2, [], []))).toBe(false);
  });

  it("never goes down when the settled point moves back (F.1.4)", () => {
    // 20 s stored up to c, 1 s live after it.
    const c = D + HOUR;
    const before = add(siteTop(20 * SEC, 0), siteLive(c, [youtube(SEC)], []));
    // No input: the pending time starts 8 s before c, so the stored part is
    // asked for up to there, and the live part holds the rest.
    const after = add(
      siteTop(12 * SEC, 0),
      siteLive(c - 8 * SEC, [youtube(10 * SEC)], []),
    );
    expect(after.top.entries[0]?.used_ms).toBeGreaterThanOrEqual(
      before.top.entries[0]?.used_ms ?? 0,
    );
  });

  it("adds nothing to a range without the live day", () => {
    const week = { from_ms: D - 7 * 24 * HOUR, to_ms: D };
    const t = { ...siteTop(10 * MIN, 0), range: week };
    const { top, current } = add(t, siteLive(D + HOUR, [youtube(7 * SEC)], []));
    expect(top.entries[0]?.used_ms).toBe(10 * MIN);
    expect(current).toBeNull();
  });
});

describe("detailWithLive", () => {
  const VIDEO = "https://youtube.com/watch?v=1";
  const detail: Detail = {
    range: DAY,
    total: 2,
    entries: [
      { title: "Video", url: VIDEO, used_ms: 4 * MIN },
      { title: "Feed", url: null, used_ms: MIN },
    ].map((e) => ({ ...e, active_ms: e.used_ms, passive_ms: 0, afk_ms: 0 })),
  };
  const of = { block: "browser", parent: "site:youtube.com" } as const;
  const used = (children: LiveChild[]) =>
    detailWithLive(detail, siteLive(D + HOUR, [], children), of).entries.map(
      (e) => e.used_ms,
    );

  it("adds live time to pages by URL and to the others by title (F.1.1)", () => {
    expect(
      used([
        liveChild("site:youtube.com", { url: VIDEO }, 9 * SEC),
        liveChild("site:youtube.com", { title: "Feed" }, 2 * SEC),
      ]),
    ).toEqual([4 * MIN + 9 * SEC, MIN + 2 * SEC]);
  });

  it("adds nothing of another entry's rows", () => {
    expect(used([liveChild("app:3", { title: "Feed" }, 2 * SEC)])).toEqual([
      4 * MIN,
      MIN,
    ]);
  });
});

describe("nowRow (task 4.10.4)", () => {
  const withNow = (row: Live["now"]): Live => ({
    ...live(D, D + SEC, {}),
    now: row,
  });
  const now = (r: { block: "browser"; key: string } | null): Live["now"] => ({
    label: { type: "app", name: "Google Chrome" },
    site: "youtube.com",
    state: "active",
    since_ms: D,
    pending_since_ms: null,
    row: r,
    page: "https://youtube.com/watch?v=1",
    playing: [],
  });

  it("names the row and page in front on Today only", () => {
    const l = withNow(now({ block: "browser", key: "site:youtube.com" }));
    expect(nowRow(l, true)).toEqual({
      block: "browser",
      key: "site:youtube.com",
      page: "https://youtube.com/watch?v=1",
    });
    expect(nowRow(l, false)).toBeNull();
  });

  it("highlights nothing for desktop, away or without live data", () => {
    expect(nowRow(withNow(now(null)), true)).toBeNull();
    expect(nowRow(withNow(null), true)).toBeNull();
    expect(nowRow(null, true)).toBeNull();
  });
});
