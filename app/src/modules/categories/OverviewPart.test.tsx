// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { CategoriesOverview, CategoriesPage } from "../../api";
import { RangeContext, type ShownRange } from "../../shell/RangeContext";
import { OverviewPart } from "./OverviewPart";

const mocks = vi.hoisted(() => ({ categoriesOverview: vi.fn() }));
vi.mock("../../api", async (importActual) => ({
  ...(await importActual<typeof import("../../api")>()),
  ...mocks,
}));
afterEach(cleanup);

const shown: ShownRange = {
  range: {
    kind: "week",
    day: "2026-12-10",
    today: "2026-12-10",
  },
  onKind: vi.fn(),
  onStep: vi.fn(),
  onToday: vi.fn(),
  onDay: vi.fn(),
};
const page = {
  categories: [
    { id: 7, parent: null, name: "Video", color: "#000001", productivity: 4 },
  ],
  game: false,
  rules: [],
  level_ms: [0, 0, 0, 0, 0],
} as unknown as CategoriesPage;
const day = {
  categories: [{ id: 7, total_ms: 60_000, own_ms: 0 }],
  uncategorized_ms: 0,
  private_ms: 0,
};
const overview: CategoriesOverview = {
  ...day,
  levels: [],
  total_ms: 60_000,
  days: [
    { day: "2026-12-09", ...day },
    { day: "2026-12-10", ...day },
  ],
  entries: [
    {
      kind: "site",
      category: 7,
      name: "example.com",
      value: "example.com",
      ms: 60_000,
      game: false,
      rules: [],
      level_ms: [0, 0, 0, 0, 0],
      pages: [],
    },
  ],
};

describe("OverviewPart", () => {
  it("shows the cards of the range and moves an entry", async () => {
    mocks.categoriesOverview.mockResolvedValue(overview);
    const show = vi.fn();
    render(
      <RangeContext value={shown}>
        <OverviewPart page={page} show={show} />
      </RangeContext>,
    );
    await screen.findByText("100 %");
    expect(mocks.categoriesOverview).toHaveBeenCalledWith({
      kind: "week",
      day: "2026-12-10",
    });
    screen.getByLabelText("Time per day");
    fireEvent.click(screen.getByLabelText("Move example.com"));
    expect(show).toHaveBeenCalledWith({
      box: "rule",
      periodMs: 60_000,
      start: expect.objectContaining({
        match_type: "domain",
        pattern: "example.com",
        category: 7,
      }) as unknown,
    });
  });
});
