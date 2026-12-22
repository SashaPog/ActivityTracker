// @vitest-environment jsdom
import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
} from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { ApiError, type OverlaySettings, type OverlayStatus } from "../../api";
import { OverlayPage } from "./OverlayPage";

const mocks = vi.hoisted(() => ({
  overlayGet: vi.fn(),
  overlaySet: vi.fn(),
  overlayMoveStart: vi.fn(),
  onOverlayChanged: vi.fn(),
}));
vi.mock("../../api", async (importActual) => ({
  ...(await importActual<typeof import("../../api")>()),
  ...mocks,
}));

const on = { on: true, position: { type: "corner", corner: "top_left" } };
const settings: OverlaySettings = {
  enabled: true,
  visible: true,
  hotkey: "Ctrl+Shift+O",
  layout: "combined",
  position: { type: "corner", corner: "top_right" },
  widgets: {
    order: ["pill", "card", "blocks"],
    pill: { ...on, items: { app: true, session: true, afk: true } },
    card: {
      ...on,
      on: false,
      items: {
        state: true,
        session: true,
        bar: true,
        today: true,
        app_today: true,
      },
    },
    blocks: {
      ...on,
      on: false,
      items: { app: true, browser: true, games: true, apps: true, today: true },
    },
  },
  opacity: 80,
  auto_hide: "off",
  session_rule: "restart",
  session_keep_min: 5,
  show_seconds: true,
} as OverlaySettings;

const status = (s: OverlaySettings = settings): OverlayStatus => ({
  settings: s,
  hotkey_error: null,
  move_mode: false,
});

beforeEach(() => {
  mocks.overlayGet.mockResolvedValue(status());
  mocks.overlaySet.mockImplementation((s: OverlaySettings) =>
    Promise.resolve(status(s)),
  );
  mocks.onOverlayChanged.mockResolvedValue(() => undefined);
});
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

describe("OverlayPage", () => {
  it("shows only the main switch while the overlay is off", async () => {
    mocks.overlayGet.mockResolvedValue(status({ ...settings, enabled: false }));
    render(<OverlayPage />);
    await screen.findByLabelText("Overlay");
    expect(screen.queryByLabelText("Showing")).toBeNull();
    expect(screen.queryByLabelText("Widgets")).toBeNull();
  });

  it("shows the load error when there is no status", async () => {
    mocks.overlayGet.mockRejectedValue(new ApiError("unknown", "no tracker"));
    render(<OverlayPage />);
    expect(await screen.findByText("no tracker")).toBeTruthy();
  });

  it("saves the whole settings with the one change", async () => {
    render(<OverlayPage />);
    fireEvent.click(await screen.findByLabelText(/Only show over games/));
    expect(mocks.overlaySet).toHaveBeenCalledWith({
      ...settings,
      auto_hide: "games",
    });
  });

  it("saves the opacity only when the slider is let go", async () => {
    render(<OverlayPage />);
    const slider = await screen.findByLabelText<HTMLInputElement>(/Opacity/);
    fireEvent.change(slider, { target: { value: "55" } });
    fireEvent.change(slider, { target: { value: "60" } });
    // Dragging only moves the number on the screen.
    expect(mocks.overlaySet).not.toHaveBeenCalled();
    expect(screen.getByText("Opacity 60%")).toBeTruthy();
    fireEvent.pointerUp(slider);
    expect(mocks.overlaySet).toHaveBeenCalledTimes(1);
    expect(mocks.overlaySet).toHaveBeenLastCalledWith({
      ...settings,
      opacity: 60,
    });
  });

  it("saves the opacity after a key too, and not when nothing moved", async () => {
    render(<OverlayPage />);
    const slider = await screen.findByLabelText<HTMLInputElement>(/Opacity/);
    fireEvent.keyUp(slider, { key: "ArrowLeft" });
    expect(mocks.overlaySet).not.toHaveBeenCalled();
    fireEvent.change(slider, { target: { value: "75" } });
    fireEvent.keyUp(slider, { key: "ArrowLeft" });
    expect(mocks.overlaySet).toHaveBeenLastCalledWith({
      ...settings,
      opacity: 75,
    });
  });

  it("turns a widget on and moves one down", async () => {
    render(<OverlayPage />);
    fireEvent.click(await screen.findByRole("checkbox", { name: /^B · Card/ }));
    const sent = mocks.overlaySet.mock.calls[0]?.[0] as OverlaySettings;
    expect(sent.widgets.card.on).toBe(true);
    fireEvent.click(screen.getByLabelText("Move A · Mini pill down"));
    const moved = mocks.overlaySet.mock.calls[1]?.[0] as OverlaySettings;
    expect(moved.widgets.order).toEqual(["card", "pill", "blocks"]);
  });

  it("disables the first Up and the last Down", async () => {
    render(<OverlayPage />);
    const up = await screen.findByLabelText("Move A · Mini pill up");
    const down = screen.getByLabelText("Move C · Blocks down");
    expect((up as HTMLButtonElement).disabled).toBe(true);
    expect((down as HTMLButtonElement).disabled).toBe(true);
  });

  it("shows the error of a failed save", async () => {
    mocks.overlaySet.mockRejectedValue(new ApiError("unknown", "nope"));
    render(<OverlayPage />);
    fireEvent.click(await screen.findByLabelText(/Show seconds/));
    expect(await screen.findByText("nope")).toBeTruthy();
  });

  it("warns when the hotkey is taken", async () => {
    mocks.overlayGet.mockResolvedValue({
      ...status(),
      hotkey_error: "Ctrl+Shift+O is in use by another app",
    });
    render(<OverlayPage />);
    expect((await screen.findByRole("alert")).textContent).toContain(
      "in use by another app",
    );
  });

  it("reloads when Rust says the overlay changed", async () => {
    render(<OverlayPage />);
    await screen.findByLabelText("Overlay");
    const reload = mocks.onOverlayChanged.mock.calls[0]?.[0] as () => void;
    act(() => {
      reload();
    });
    await vi.waitFor(() => {
      expect(mocks.overlayGet).toHaveBeenCalledTimes(2);
    });
  });
});
