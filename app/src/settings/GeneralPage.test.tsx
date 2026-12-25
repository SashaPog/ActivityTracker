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
  settingsSet: vi.fn(),
  autostartGet: vi.fn(),
  autostartSet: vi.fn(),
}));
vi.mock("../api", async (importActual) => ({
  ...(await importActual<typeof import("../api")>()),
  ...mocks,
}));

beforeEach(() => {
  mocks.settingsGet.mockResolvedValue({
    "dashboard.show_seconds": true,
    "ui.guide": false,
    "ui.layout": "ledger",
    "ui.calm": true,
  });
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
    const seconds = await screen.findByLabelText(/Show seconds/);
    const start = await screen.findByLabelText(/Start with Windows/);
    expect((seconds as HTMLInputElement).checked).toBe(true);
    expect((start as HTMLInputElement).checked).toBe(false);
  });

  it("saves a switch, and shows it only once saved", async () => {
    page();
    const seconds =
      await screen.findByLabelText<HTMLInputElement>(/Show seconds/);
    fireEvent.click(seconds);
    expect(mocks.settingsSet).toHaveBeenCalledWith({
      "dashboard.show_seconds": false,
    });
    await vi.waitFor(() => {
      expect(seconds.checked).toBe(false);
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
    fireEvent.click(screen.getByLabelText(/Calm mode/));
    expect(mocks.settingsSet).toHaveBeenCalledWith({ "ui.calm": false });
  });

  it("brings the dashboard's guide back", async () => {
    page();
    const again = await screen.findByRole<HTMLButtonElement>("button", {
      name: "Show again",
    });
    fireEvent.click(again);
    expect(mocks.settingsSet).toHaveBeenCalledWith({ "ui.guide": true });
    await vi.waitFor(() => {
      expect(again.disabled).toBe(true);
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
    const seconds =
      await screen.findByLabelText<HTMLInputElement>(/Show seconds/);
    fireEvent.click(seconds);
    expect(await screen.findByText("disk full")).toBeTruthy();
    expect(seconds.checked).toBe(true);
  });

  it("shows the error when loading fails", async () => {
    mocks.settingsGet.mockRejectedValue(new ApiError("unknown", "no db"));
    page();
    expect(await screen.findByText("no db")).toBeTruthy();
    expect(screen.queryByLabelText(/Show seconds/)).toBeNull();
  });
});
