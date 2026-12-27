// @vitest-environment jsdom
import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { AppInfo } from "../api";
import { AppRulesCard } from "./AppRulesCard";

const api = vi.hoisted(() => ({
  appsList: vi.fn(),
  appSetKind: vi.fn(() => Promise.resolve()),
  appUpdate: vi.fn(() => Promise.resolve()),
}));
vi.mock("../api", async (importActual) => ({
  ...(await importActual<typeof import("../api")>()),
  ...api,
}));

const app = (id: number, name: string, over: Partial<AppInfo> = {}) => ({
  id,
  name,
  exe_name: `${name.toLowerCase()}.exe`,
  kind: "app",
  kind_manual: false,
  auto_kind: "app",
  threshold_s: null,
  signals: null,
  default_threshold_s: 180,
  default_signals: { sound: true, video: true, fullscreen: true, mic: true },
  ...over,
});

const field = (name: string) =>
  screen.getByLabelText<HTMLInputElement>(`${name}: idle after, seconds`);

async function show(apps: unknown[]) {
  api.appsList.mockResolvedValue(apps);
  render(<AppRulesCard />);
  await waitFor(() => {
    expect(api.appsList).toHaveBeenCalled();
  });
  await screen.findByRole("list");
}

beforeEach(() => {
  vi.clearAllMocks();
});
afterEach(cleanup);

describe("AppRulesCard", () => {
  it("saves typed seconds on Enter, moved into the allowed range", async () => {
    await show([app(1, "Code")]);
    fireEvent.change(field("Code"), { target: { value: "5" } });
    expect(api.appUpdate).not.toHaveBeenCalled();
    fireEvent.keyDown(field("Code"), { key: "Enter" });
    expect(api.appUpdate).toHaveBeenCalledWith(1, 30, null);
  });

  it("drops what was typed on Escape, and inherits on an empty field", async () => {
    await show([app(1, "Code", { threshold_s: 600 })]);
    fireEvent.change(field("Code"), { target: { value: "90" } });
    fireEvent.keyDown(field("Code"), { key: "Escape" });
    expect(field("Code").value).toBe("600");
    fireEvent.change(field("Code"), { target: { value: "" } });
    fireEvent.blur(field("Code"));
    expect(api.appUpdate).toHaveBeenCalledWith(1, null, null);
  });

  it("offers Reset only for a changed app, and clears all of it", async () => {
    await show([
      app(1, "Code"),
      app(2, "Aion", {
        signals: { sound: false, video: false, fullscreen: false, mic: false },
      }),
    ]);
    expect(screen.queryByLabelText("Reset Code")).toBeNull();
    fireEvent.click(screen.getByLabelText("Reset Aion"));
    await waitFor(() => {
      expect(api.appUpdate).toHaveBeenCalledWith(2, null, null);
    });
    expect(api.appSetKind).toHaveBeenCalledWith(2, null);
  });

  it("keeps the other ticks when one changes", async () => {
    await show([app(1, "Code")]);
    fireEvent.click(screen.getByLabelText("Fullscreen"));
    expect(api.appUpdate).toHaveBeenCalledWith(1, null, {
      sound: true,
      video: true,
      fullscreen: false,
      mic: true,
    });
  });

  it("shows 20 apps at first, more on request, and searches all", async () => {
    await show(Array.from({ length: 25 }, (_, i) => app(i, `App${String(i)}`)));
    expect(screen.getAllByRole("listitem")).toHaveLength(20);
    fireEvent.click(screen.getByText(/Show 5 more/));
    expect(screen.getAllByRole("listitem")).toHaveLength(25);
    fireEvent.change(screen.getByLabelText("Search apps"), {
      target: { value: "app24" },
    });
    expect(screen.getAllByRole("listitem")).toHaveLength(1);
  });
});
