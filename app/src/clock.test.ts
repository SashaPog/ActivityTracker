import { afterEach, expect, it, vi } from "vitest";
import {
  hourText,
  localTime,
  setTimeFormat,
  shortHour,
  tickTime,
} from "./clock";

const api = vi.hoisted(() => ({ windowsClock24h: vi.fn() }));
vi.mock("./api", () => api);

const at = (h: number, m = 0) => new Date(2026, 0, 5, h, m).getTime();

afterEach(() => setTimeFormat("24h"));

it("writes 24 hours", async () => {
  await setTimeFormat("24h");
  expect([localTime(at(0, 5)), localTime(at(18, 30))]).toEqual([
    "00:05",
    "18:30",
  ]);
  expect([tickTime(at(4)), hourText(4), shortHour(4)]).toEqual([
    "04:00",
    "04:00",
    "04",
  ]);
});

it("writes 12 hours, with midnight and noon as 12", async () => {
  await setTimeFormat("12h");
  // Some versions put a narrow space before AM.
  const plain = (s: string) => s.replace(/\s/g, " ");
  expect(plain(localTime(at(0, 5)))).toBe("12:05 AM");
  expect(plain(tickTime(at(12)))).toBe("12 PM");
  expect([hourText(0), hourText(12), shortHour(23)]).toEqual([
    "12 AM",
    "12 PM",
    "11 PM",
  ]);
});

it("asks Windows for `system`, and takes 24 hours if it does not say", async () => {
  api.windowsClock24h.mockResolvedValue(false);
  await setTimeFormat("system");
  expect(hourText(18)).toBe("6 PM");
  api.windowsClock24h.mockRejectedValue(new Error("x"));
  await setTimeFormat("system");
  expect(hourText(18)).toBe("18:00");
});
