// @vitest-environment jsdom
import { afterEach, expect, it, vi } from "vitest";
import { isStill, setMotion } from "./motion";

const windowsReduces = (matches: boolean) => {
  vi.stubGlobal("matchMedia", () => ({ matches }));
};

afterEach(() => {
  vi.unstubAllGlobals();
  setMotion("on");
});

it.each([
  ["on", true, false],
  ["on", false, false],
  ["off", false, true],
  ["system", true, true],
  ["system", false, false],
])("%s with Windows reducing: %s → still: %s", (choice, reduces, still) => {
  windowsReduces(reduces);
  setMotion(choice);
  expect(isStill()).toBe(still);
});
