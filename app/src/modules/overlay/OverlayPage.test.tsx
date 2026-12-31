// @vitest-environment jsdom
import {
  act,
  cleanup,
  fireEvent,
  render,
  screen,
} from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  ApiError,
  type OverlaySettings,
  type OverlayStatus,
  type WidgetInfo,
} from "../../api";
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

const at = { type: "corner", corner: "top_left" } as const;
const widget = (on: boolean, keys: string[]) => ({
  on,
  items: Object.fromEntries(keys.map((k) => [k, true])),
  position: at,
});
const settings: OverlaySettings = {
  enabled: true,
  visible: true,
  hotkey: "Ctrl+Shift+O",
  layout: "combined",
  position: { type: "corner", corner: "top_right" },
  widgets: {
    order: ["pill", "card", "blocks"],
    widgets: {
      pill: widget(true, ["app", "session", "afk"]),
      card: widget(false, ["state", "session", "bar", "today", "app_today"]),
      blocks: widget(false, ["app", "browser", "games", "apps", "today"]),
    },
  },
  opacity: 80,
  auto_hide: "off",
  session_rule: "restart",
  session_keep_min: 5,
  show_seconds: true,
};

/** What the widget table sends (the names the card shows). */
const widgetInfos: WidgetInfo[] = [
  ["pill", "A · Mini pill"],
  ["card", "B · Card"],
  ["blocks", "C · Blocks"],
].map(([id, name]) => ({
  id,
  name,
  hint: "",
  available: true,
  items: [{ key: "app", label: "App" }],
}));

const status = (s: OverlaySettings = settings): OverlayStatus => ({
  settings: s,
  defaults: settings,
  widgets: widgetInfos,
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
    expect(screen.queryByText("Shown now")).toBeNull();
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

  it("saves the opacity at every step, so the overlay follows the drag", async () => {
    render(<OverlayPage />);
    const slider = await screen.findByLabelText<HTMLInputElement>(/Opacity/);
    fireEvent.change(slider, { target: { value: "55" } });
    fireEvent.change(slider, { target: { value: "60" } });
    expect(mocks.overlaySet).toHaveBeenCalledTimes(2);
    expect(mocks.overlaySet).toHaveBeenLastCalledWith({
      ...settings,
      opacity: 60,
    });
    // The number shows the drag at once, before the stored value follows.
    expect(screen.getByText("60 %")).toBeTruthy();
  });

  it("turns a widget on and moves one down", async () => {
    render(<OverlayPage />);
    fireEvent.click(await screen.findByRole("checkbox", { name: /^B · Card/ }));
    const sent = mocks.overlaySet.mock.calls[0]?.[0] as OverlaySettings;
    expect(sent.widgets.widgets.card.on).toBe(true);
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
