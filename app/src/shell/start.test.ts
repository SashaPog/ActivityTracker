// @vitest-environment jsdom
import { cleanup, renderHook } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { useStart } from "./start";

const settingsGet = vi.hoisted(() => vi.fn());
vi.mock("../api", async (importActual) => ({
  ...(await importActual<typeof import("../api")>()),
  settingsGet,
}));

afterEach(cleanup);

it("opens on the chosen range, once it is known", async () => {
  settingsGet.mockResolvedValue({
    "ui.open_kind": "week",
    "ui.time_format": "24h",
  });
  const { result } = renderHook(useStart);
  expect(result.current.isReady).toBe(false);
  await vi.waitFor(() => {
    expect(result.current.isReady).toBe(true);
  });
  expect(result.current.kind).toBe("week");
});

it("opens on today when the settings do not load", async () => {
  settingsGet.mockRejectedValue(new Error("x"));
  const { result } = renderHook(useStart);
  await vi.waitFor(() => {
    expect(result.current.isReady).toBe(true);
  });
  expect(result.current.kind).toBe("day");
});
