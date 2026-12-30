// @vitest-environment jsdom
import {
  cleanup,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { AppInfo } from "../../api";
import { AppsTab } from "./AppsTab";

const api = vi.hoisted(() => ({
  appsList: vi.fn(),
  appSetKind: vi.fn(() => Promise.resolve()),
  appUpdate: vi.fn(() => Promise.resolve()),
}));
vi.mock("../../api", async (importActual) => ({
  ...(await importActual<typeof import("../../api")>()),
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
  render(<AppsTab />);
  await waitFor(() => {
    expect(api.appsList).toHaveBeenCalled();
  });
  await screen.findByRole("table");
}

beforeEach(() => {
  vi.clearAllMocks();
});
afterEach(cleanup);

describe("AppsTab", () => {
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

  it("offers Default for a changed app, and takes it all back", async () => {
    const none = { sound: false, video: false, fullscreen: false, mic: false };
    await show([
      app(1, "Code"),
      app(2, "Aion", { signals: none, threshold_s: 34 }),
    ]);
    expect(screen.queryByLabelText("Code: back to default")).toBeNull();
    fireEvent.click(screen.getByLabelText("Aion: back to default"));
    await waitFor(() => {
      expect(api.appUpdate).toHaveBeenCalledWith(2, null, null);
    });
    expect(api.appSetKind).not.toHaveBeenCalled();
  });

  it("shows 8 apps at first, the rest in a window, and filters", async () => {
    const many = Array.from({ length: 10 }, (_, i) =>
      app(i, `App${String(i)}`),
    );
    await show([...many, app(20, "Aion", { kind: "game" })]);
    expect(screen.getAllByRole("row")).toHaveLength(9);
    fireEvent.click(screen.getByText("+ 3 more"));
    expect(screen.getByRole("dialog")).toBeDefined();
    fireEvent.click(screen.getByText("Close"));
    fireEvent.click(screen.getByText("Games"));
    expect(screen.getAllByRole("row")).toHaveLength(2);
    fireEvent.change(screen.getByLabelText("Search apps and games"), {
      target: { value: "code" },
    });
    expect(screen.getByText("Nothing matches.")).toBeDefined();
  });
});
