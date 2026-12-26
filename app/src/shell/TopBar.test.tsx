// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { TopBar } from "./TopBar";

afterEach(cleanup);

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
    dayStartHour: 4,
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

  it("shows the day picked in the calendar, never one after today", () => {
    const a = show("2026-12-08");
    const calendar = screen.getByLabelText<HTMLInputElement>("Pick a day");
    expect(calendar.max).toBe("2026-12-10");
    fireEvent.change(calendar, { target: { value: "2026-12-01" } });
    expect(a.onDay).toHaveBeenCalledWith("2026-12-01");
    fireEvent.change(calendar, { target: { value: "" } });
    expect(a.onDay).toHaveBeenCalledTimes(1);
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
    fireEvent.click(button("Intermediate"));
    expect(a.onLevel).toHaveBeenCalledWith("intermediate");
  });
});
