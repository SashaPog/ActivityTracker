// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { TopEntry } from "../api";
import { DashboardViewProvider } from "./DashboardView";
import { DetailedRow } from "./DetailedRow";

const api = vi.hoisted(() => ({
  statsBlockDetail: vi.fn(() =>
    Promise.resolve({
      range: { from_ms: 0, to_ms: 1 },
      entries: [
        {
          title: "notes.txt",
          url: null,
          active_ms: 60_000,
          passive_ms: 0,
          afk_ms: 0,
          used_ms: 60_000,
        },
      ],
      total: 1,
    }),
  ),
  onLive: vi.fn(() => Promise.resolve(() => undefined)),
  liveNow: vi.fn(() => Promise.resolve(null)),
}));
vi.mock("../api", async (importActual) => ({
  ...(await importActual<typeof import("../api")>()),
  ...api,
}));

afterEach(cleanup);

const entry: TopEntry = {
  id: "app:1",
  key: { type: "app", id: 1 },
  name: "Notepad",
  exe_name: "notepad.exe",
  active_ms: 120_000,
  passive_ms: 0,
  afk_ms: 60_000,
  used_ms: 180_000,
};

const onOneRow = vi.fn();
const row = (block: "apps" | "games", oneRow = false) => (
  <ul>
    <DetailedRow
      block={block}
      entry={entry}
      label="Notepad"
      tile={null}
      pct={50}
      nowPage={undefined}
      oneRow={oneRow}
      onOneRow={onOneRow}
    />
  </ul>
);

describe("DetailedRow", () => {
  it("shows a game's whole time and how much was played; it opens to sessions", () => {
    const view = render(row("games"));
    expect(view.container.textContent).toContain("played");
    expect(view.container.textContent).toMatch(/3\smin/);
    expect(
      screen.getByRole("button", { name: "Show sessions of Notepad" }),
    ).toBeTruthy();
  });

  const shown = (oneRow = false) =>
    render(
      <DashboardViewProvider
        value={{
          kind: "day",
          day: "2026-12-10",
          isToday: false,
          isCurrent: true,
          seconds: true,
          detailed: true,
        }}
      >
        {row("apps", oneRow)}
      </DashboardViewProvider>,
    );

  it("opens an app to its window titles", async () => {
    shown();
    fireEvent.click(screen.getByLabelText("Show window titles of Notepad"));
    expect(await screen.findByText("notes.txt")).toBeDefined();
    expect(
      screen.getByLabelText("Hide window titles of Notepad"),
    ).toBeDefined();
  });

  it("can be kept as one row, and listed again (F.1.14)", async () => {
    shown();
    fireEvent.click(screen.getByLabelText("Show window titles of Notepad"));
    fireEvent.click(await screen.findByText("Show as one row"));
    expect(onOneRow).toHaveBeenLastCalledWith(true);
    cleanup();
    shown(true);
    expect(screen.queryByText("notes.txt")).toBeNull();
    fireEvent.click(
      screen.getByLabelText("List the window titles of Notepad again"),
    );
    expect(onOneRow).toHaveBeenLastCalledWith(false);
  });
});
