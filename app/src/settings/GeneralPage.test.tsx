// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { ApiError } from "../api";
import { GeneralPage } from "./GeneralPage";
import { SettingsProvider } from "./SettingsStore";

const page = () =>
  render(
    <SettingsProvider>
      <GeneralPage />
    </SettingsProvider>,
  );

const mocks = vi.hoisted(() => ({
  settingsGet: vi.fn(),
  settingsDefaults: vi.fn(),
  settingsSet: vi.fn(),
  autostartGet: vi.fn(),
  autostartSet: vi.fn(),
}));
vi.mock("../api", async (importActual) => ({
  ...(await importActual<typeof import("../api")>()),
  ...mocks,
}));

const STORED = {
  "report.notify": true,
  day_start_hour: 4,
  "ui.layout": "ledger",
  "ui.calm": true,
  "ui.motion": "on",
  "ui.theme": "dark",
  "ui.time_format": "24h",
  "ui.open_kind": "day",
};

beforeEach(() => {
  mocks.settingsGet.mockResolvedValue(STORED);
  mocks.settingsDefaults.mockResolvedValue({ ...STORED, "ui.calm": false });
  mocks.settingsSet.mockResolvedValue(undefined);
  mocks.autostartGet.mockResolvedValue({ available: true, enabled: false });
  mocks.autostartSet.mockResolvedValue(undefined);
});
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

describe("GeneralPage", () => {
  it("shows both switches as stored", async () => {
    page();
    const notify = await screen.findByLabelText(
      /Notify when the weekly report/,
    );
    const start = await screen.findByLabelText(/Start with Windows/);
    expect((notify as HTMLInputElement).checked).toBe(true);
    expect((start as HTMLInputElement).checked).toBe(false);
  });

  it("saves a switch, and shows it only once saved", async () => {
    page();
    const notify = await screen.findByLabelText<HTMLInputElement>(
      /Notify when the weekly report/,
    );
    fireEvent.click(notify);
    expect(mocks.settingsSet).toHaveBeenCalledWith({
      "report.notify": false,
    });
    await vi.waitFor(() => {
      expect(notify.checked).toBe(false);
    });
  });

  it("chooses the design and the calm mode", async () => {
    page();
    const classic = await screen.findByRole("button", { name: /^Classic/ });
    const ledger = screen.getByRole("button", { name: /^Ledger/ });
    expect(ledger.getAttribute("aria-pressed")).toBe("true");
    fireEvent.click(classic);
    expect(mocks.settingsSet).toHaveBeenCalledWith({ "ui.layout": "classic" });
    await vi.waitFor(() => {
      expect(classic.getAttribute("aria-pressed")).toBe("true");
    });
    fireEvent.click(screen.getByRole("checkbox", { name: /Calm mode/ }));
    expect(mocks.settingsSet).toHaveBeenCalledWith({ "ui.calm": false });
  });

  it("turns the animations off, and the window stands still once saved", async () => {
    page();
    const off = await screen.findByRole("button", { name: "Off" });
    const on = screen.getByRole("button", { name: "On" });
    expect(on.getAttribute("aria-pressed")).toBe("true");
    fireEvent.click(off);
    expect(mocks.settingsSet).toHaveBeenCalledWith({ "ui.motion": "off" });
    await vi.waitFor(() => {
      expect(document.documentElement.hasAttribute("data-still")).toBe(true);
    });
    fireEvent.click(on);
    await vi.waitFor(() => {
      expect(document.documentElement.hasAttribute("data-still")).toBe(false);
    });
  });

  it("changes the theme at once, once saved", async () => {
    page();
    fireEvent.click(await screen.findByRole("button", { name: "Light" }));
    expect(mocks.settingsSet).toHaveBeenCalledWith({ "ui.theme": "light" });
    await vi.waitFor(() => {
      expect(document.documentElement.dataset.theme).toBe("light");
    });
  });

  it("resets one setting, and only a changed one can be", async () => {
    page();
    const reset = await screen.findByRole("button", { name: /^Reset/ });
    expect(screen.getAllByRole("button", { name: /^Reset/ })).toHaveLength(1);
    fireEvent.click(reset);
    expect(mocks.settingsSet).toHaveBeenCalledWith({ "ui.calm": false });
    await vi.waitFor(() => {
      expect(screen.queryByRole("button", { name: /^Reset/ })).toBeNull();
    });
  });

  it("turns Start with Windows on", async () => {
    page();
    fireEvent.click(await screen.findByLabelText(/Start with Windows/));
    expect(mocks.autostartSet).toHaveBeenCalledWith(true);
  });

  it("explains that a dev build has no autostart", async () => {
    mocks.autostartGet.mockResolvedValue({ available: false, enabled: false });
    page();
    expect(
      await screen.findByText(/only available in the installed app/),
    ).toBeTruthy();
    expect(screen.queryByLabelText(/Start with Windows/)).toBeNull();
  });

  it("shows the error when a save fails, and keeps the old value", async () => {
    mocks.settingsSet.mockRejectedValue(new ApiError("unknown", "disk full"));
    page();
    const notify = await screen.findByLabelText<HTMLInputElement>(
      /Notify when the weekly report/,
    );
    fireEvent.click(notify);
    expect(await screen.findByText("disk full")).toBeTruthy();
    expect(notify.checked).toBe(true);
  });
});
