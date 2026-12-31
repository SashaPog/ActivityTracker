// @vitest-environment jsdom
// Every card of the dashboard while it loads, and with nothing to show (P.1).
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import type { ReactNode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { MANIFESTS } from "../modules";
import { DashboardViewProvider } from "./DashboardView";
import { DayRail } from "./DayRail";
import { DaysRail } from "./DaysRail";
import { LiveProvider } from "./useLive";

const range = { from_ms: 0, to_ms: 86_400_000 };
const none = { active_ms: 0, passive_ms: 0, afk_ms: 0, used_ms: 0 };
const EMPTY = {
  statsSummary: { range, ...none, away_ms: 0, desktop_ms: 0 },
  statsBlocks: { range, browser: none, games: none, apps: none },
  statsTop: { range, entries: [], total: 0 },
  statsStrips: { range, days: [{ day: "2026-12-09", range, bars: [] }] },
  statsRail: { range, stretches: [], background: [] },
  statsDays: { range, days: [{ day: "2026-12-09", range, ...none }] },
  statsBackground: { range, watch_ms: 0, audio_ms: 0 },
  statsPlayed: { stretches: [], sources: [] },
  statsFocus: { sessions: [], average_ms: 0, longest_ms: 0, days: [] },
  statsSwitches: { total: 0, per_hour: 0, by: [] },
  statsHeatmap: { days: [], days_with_data: 0, day_start_hour: 4 },
  categoriesGet: {
    categories: [],
    rules: [],
    levels: ["Focus work"],
    aliases: [],
    undo: null,
  },
  categoriesOverview: { entries: [], levels: [0, 0, 0, 0, 0], days: [] },
};

const db = vi.hoisted(() => ({ answers: null as object | null }));
vi.mock("../api", async (importActual) => {
  const real = await importActual<Record<string, unknown>>();
  const asked = Object.keys(real).filter((k) => /^(stats|categories)/.test(k));
  return {
    ...real,
    ...Object.fromEntries(
      asked.map((name) => [
        name,
        () =>
          db.answers === null
            ? new Promise(() => undefined)
            : Promise.resolve((db.answers as Record<string, unknown>)[name]),
      ]),
    ),
    liveNow: () => Promise.resolve(null),
    onLive: () => Promise.resolve(() => undefined),
  };
});

const cards: [string, ReactNode][] = [
  ...MANIFESTS.flatMap((m) =>
    (m.cards ?? []).map(({ id, Card }): [string, ReactNode] => [
      id,
      <Card key={id} off={false} />,
    ]),
  ),
  ["day rail", <DayRail key="r" selected={null} onSelect={vi.fn()} />],
  ["days rail", <DaysRail key="d" today={null} onOpenDay={vi.fn()} />],
];

/** Each test asks for its own day: one ask is shared by all (`once.ts`). */
let asked = 0;
const nextDay = () => new Date(++asked * 86_400_000).toISOString().slice(0, 10);

const show = (card: ReactNode, isCurrent: boolean) =>
  render(
    <LiveProvider>
      <DashboardViewProvider
        value={{
          // A week: the hour grid is not there for a day.
          kind: "week",
          day: nextDay(),
          isToday: false,
          isCurrent,
          seconds: true,
          detailed: false,
        }}
      >
        {card}
      </DashboardViewProvider>
    </LiveProvider>,
  );

beforeEach(() => {
  db.answers = null;
});
afterEach(cleanup);

it("covers every card", () => {
  expect(cards.length).toBeGreaterThanOrEqual(12);
});

describe.each(cards)("the card %s", (_, card) => {
  it("shows plates while it loads", () => {
    const { container } = show(card, true);
    expect(container.querySelector(".bone")).not.toBeNull();
  });

  it.each([true, false])("says there is nothing (now: %s)", async (current) => {
    db.answers = EMPTY;
    const { container } = show(card, current);
    await waitFor(() => {
      expect(container.querySelector(".bone")).toBeNull();
      expect(container.textContent).toMatch(/Nothing|No [a-z]/i);
    });
  });
});

it("says of a finished range that the tracker was not running", async () => {
  db.answers = EMPTY;
  show(cards.find(([id]) => id === "summary")?.[1], false);
  expect(await screen.findByText("No data")).toBeTruthy();
});
