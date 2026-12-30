// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, it, vi, expect } from "vitest";
import type { Timeline } from "../../api";
import { RangeContext, type ShownRange } from "../../shell/RangeContext";
import { TimelineScreen } from "./TimelineScreen";

const mocks = vi.hoisted(() => ({
  statsTimeline: vi.fn(),
  categoriesGet: vi.fn(),
  settingsGet: vi.fn(),
  privacyGet: vi.fn(),
}));
vi.mock("../../api", async (importActual) => ({
  ...(await importActual<typeof import("../../api")>()),
  ...mocks,
}));

const start = new Date(2026, 11, 9, 4).getTime();
const timeline: Timeline = {
  range: { from_ms: start, to_ms: start + 86_400_000 },
  pieces: [
    {
      start_ms: start + 3_600_000,
      end_ms: start + 7_200_000,
      layer: "main",
      state: "active",
      kind: "site",
      name: "example.com",
      value: "example.com",
      title: "A page",
      url: null,
      category: 1,
      level: 1,
    },
  ],
};
const shown: ShownRange = {
  range: {
    kind: "day",
    day: "2026-12-09",
    today: "2026-12-10",
  },
  onKind: vi.fn(),
  onStep: vi.fn(),
  onToday: vi.fn(),
  onDay: vi.fn(),
};

beforeEach(() => {
  mocks.statsTimeline.mockResolvedValue(timeline);
  mocks.categoriesGet.mockResolvedValue({
    categories: [
      { id: 1, parent: null, name: "Work", color: "#000001", productivity: 1 },
    ],
    levels: ["Focus work", "Other work"],
  });
  mocks.settingsGet.mockResolvedValue({ "ui.layout": "ledger" });
  mocks.privacyGet.mockResolvedValue({ aliases: [], rules: [] });
});
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

const on = (range: ShownRange) => (
  <RangeContext value={range}>
    <TimelineScreen />
  </RangeContext>
);
const show = () => render(on(shown));

describe("TimelineScreen", () => {
  it("opens a stretch of the day book with what can be done", async () => {
    show();
    fireEvent.click(await screen.findByRole("button", { name: /Work/ }));
    screen.getByText("Work · Other work");
    screen.getByText("Create a rule from this");
    fireEvent.click(screen.getByText("Hide this…"));
    await screen.findByText("Add rule");
  });

  it("shows the strips and steps through them with the keyboard", async () => {
    show();
    fireEvent.click(await screen.findByText("Strips"));
    const lanes = screen.getByRole("group", { name: /^Strips:/ });
    fireEvent.keyDown(lanes, { key: "ArrowRight" });
    expect(screen.getByRole("tooltip").textContent).toMatch(
      /example\.com.*A page.*Active/,
    );
    fireEvent.keyDown(lanes, { key: "Enter" });
    screen.getByLabelText("Chosen bar");
  });

  it("does not keep a bar of another day in the panel", async () => {
    const { rerender } = show();
    fireEvent.click(await screen.findByRole("button", { name: /Work/ }));
    screen.getByLabelText("Chosen bar");
    const range = { ...shown.range, day: "2026-12-08" };
    rerender(on({ ...shown, range }));
    expect(screen.queryByLabelText("Chosen bar")).toBeNull();
  });
});
