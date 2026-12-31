// @vitest-environment jsdom
import { act, cleanup, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { setMotion } from "../shell/motion";
import { useRolling } from "./useRolling";

const HOUR = 3_600_000;
const mount = () =>
  renderHook(({ ms }) => useRolling(ms), { initialProps: { ms: HOUR } });
const pass = (ms: number) => {
  act(() => {
    vi.advanceTimersByTime(ms);
  });
};

beforeEach(() => {
  vi.useFakeTimers();
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
  setMotion("on");
});

it("rolls to a far number and ends exactly on it", () => {
  const { result, rerender } = mount();
  rerender({ ms: 2 * HOUR });
  pass(100);
  expect(result.current).toBeGreaterThan(HOUR);
  expect(result.current).toBeLessThan(2 * HOUR);
  pass(500);
  expect(result.current).toBe(2 * HOUR);
});

it("shows the next second as it is", () => {
  const { result, rerender } = mount();
  rerender({ ms: HOUR + 1000 });
  expect(result.current).toBe(HOUR + 1000);
});

it("does not roll with the animations off", () => {
  setMotion("off");
  const { result, rerender } = mount();
  rerender({ ms: 2 * HOUR });
  expect(result.current).toBe(2 * HOUR);
});
