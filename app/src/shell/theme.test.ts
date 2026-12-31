// @vitest-environment jsdom
import { renderHook } from "@testing-library/react";
import { act } from "react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { followTheme, setTheme, useShownTheme } from "./theme";

/** Windows, whose mode for apps can change. */
function windows(light: boolean) {
  const heard = new Set<() => void>();
  const answer = {
    matches: light,
    addEventListener: (_: string, f: () => void) => heard.add(f),
    removeEventListener: (_: string, f: () => void) => heard.delete(f),
  };
  vi.stubGlobal("matchMedia", () => answer);
  return (now: boolean) => {
    answer.matches = now;
    heard.forEach((f) => {
      f();
    });
  };
}

const shown = () => document.documentElement.dataset.theme;

beforeEach(() => {
  setTheme("dark");
});
afterEach(() => {
  vi.unstubAllGlobals();
});

it.each([
  ["dark", true, "dark"],
  ["light", false, "light"],
  ["system", true, "light"],
  ["system", false, "dark"],
])("%s while Windows is light: %s → %s", (choice, light, expected) => {
  windows(light);
  setTheme(choice);
  expect(shown()).toBe(expected);
});

it("follows Windows only while that is chosen, until stopped", () => {
  const change = windows(false);
  const stop = followTheme();
  change(true);
  expect(shown()).toBe("dark");
  setTheme("system");
  change(false);
  expect(shown()).toBe("dark");
  change(true);
  expect(shown()).toBe("light");
  stop();
  change(false);
  expect(shown()).toBe("light");
});

it("tells what draws with values, and keeps the choice for the next window", () => {
  const { result } = renderHook(useShownTheme);
  expect(result.current).toBe("dark");
  act(() => {
    setTheme("light");
  });
  expect(result.current).toBe("light");
  expect(localStorage.getItem("ui.theme")).toBe("light");
});
