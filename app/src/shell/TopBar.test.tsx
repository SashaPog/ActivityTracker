// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { TopBar } from "./TopBar";

afterEach(cleanup);

vi.mock("../api", async (importActual) => ({
  ...(await importActual<typeof import("../api")>()),
  statsDays: vi.fn(() => Promise.resolve({ days: [] })),
}));

function show(day: string) {
  const actions = {
    onKind: vi.fn(),
    onStep: vi.fn(),
    onToday: vi.fn(),
    onDay: vi.fn(),
    onLevel: vi.fn(),
  };
  const range = {
    kind: "day" as const,
    day,
    today: "2026-12-10",
  };
  render(<TopBar range={range} level="compact" {...actions} />);
  return actions;
}

const button = (name: string) =>
  screen.getByRole<HTMLButtonElement>("button", { name });

describe("TopBar", () => {
  it("can't go past today", () => {
    show("2026-12-10");
    expect(button("Next day").disabled).toBe(true);
    expect(button("Today").disabled).toBe(true);
  });

  it("picks a day, a week or the month in the calendar, never later", () => {
    const a = show("2026-12-08");
    const open = () => {
      fireEvent.click(
        screen.getByRole("button", { name: /open the calendar/ }),
      );
    };
    open();
    expect(button("Fri, Dec 11, 2026").disabled).toBe(true);
    fireEvent.click(button("Tue, Dec 1, 2026"));
    expect(a.onDay).toHaveBeenLastCalledWith("2026-12-01");
    expect(a.onKind).toHaveBeenLastCalledWith("day");
    open();
    fireEvent.click(button("Week 49"));
    expect(a.onDay).toHaveBeenLastCalledWith("2026-11-30");
    expect(a.onKind).toHaveBeenLastCalledWith("week");
    open();
    fireEvent.click(button("December 2026"));
    expect(a.onKind).toHaveBeenLastCalledWith("month");
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("steps, jumps to today and picks a range and a level", () => {
    const a = show("2026-12-08");
    fireEvent.click(button("Previous day"));
    fireEvent.click(button("Next day"));
    expect(a.onStep.mock.calls).toEqual([[-1], [1]]);
    fireEvent.click(button("Today"));
    expect(a.onToday).toHaveBeenCalled();
    fireEvent.click(button("Week"));
    expect(a.onKind).toHaveBeenCalledWith("week");
    fireEvent.click(button("Detailed"));
    expect(a.onLevel).toHaveBeenCalledWith("detailed");
    fireEvent.click(button("Detailed"));
    expect(a.onLevel).toHaveBeenCalledWith("detailed");
  });
});
