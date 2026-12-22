// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { DayStrip as DayStripData } from "../api";
import { DayStrip } from "./DayStrip";

// The chart is canvas: not drawn here; the keys and the tooltip are.
vi.mock("./useStripChart", () => ({
  useStripChart: () => ({ current: null }),
}));

afterEach(cleanup);

const DAY = Date.UTC(2026, 11, 9);
const HOUR = 3_600_000;
const strip: DayStripData = {
  day: "2026-12-09",
  range: { from_ms: DAY, to_ms: DAY + 24 * HOUR },
  bars: [
    { state: "active", start_ms: DAY + 9 * HOUR, end_ms: DAY + 11 * HOUR },
    { state: "afk", start_ms: DAY + 11 * HOUR, end_ms: DAY + 12 * HOUR },
  ],
};

const group = () => screen.getByRole("group");

describe("DayStrip by keyboard", () => {
  it("is a focus stop that shows no details until a key is pressed", () => {
    render(<DayStrip strip={strip} label="Wed 9" />);
    expect(group().tabIndex).toBe(0);
    expect(screen.queryByRole("tooltip")).toBeNull();
  });

  it("walks the bars with the arrows, and Escape hides the details", () => {
    render(<DayStrip strip={strip} label="Wed 9" />);
    fireEvent.keyDown(group(), { key: "ArrowRight" });
    expect(screen.getByRole("tooltip").textContent).toContain("Active");
    fireEvent.keyDown(group(), { key: "ArrowRight" });
    expect(screen.getByRole("tooltip").textContent).toContain("AFK");
    fireEvent.keyDown(group(), { key: "Home" });
    expect(screen.getByRole("tooltip").textContent).toContain("Active");
    fireEvent.keyDown(group(), { key: "Escape" });
    expect(screen.queryByRole("tooltip")).toBeNull();
  });

  it("hides the details when the focus leaves", () => {
    render(<DayStrip strip={strip} label="Wed 9" />);
    fireEvent.keyDown(group(), { key: "End" });
    expect(screen.getByRole("tooltip")).toBeTruthy();
    fireEvent.blur(group());
    expect(screen.queryByRole("tooltip")).toBeNull();
  });
});
