// @vitest-environment jsdom
import {
  cleanup,
  fireEvent,
  render,
  screen,
  within,
} from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { ApiError, type ModuleInfo } from "../api";
import { ModulesProvider } from "../shell/ModulesContext";
import { SettingsScreen } from "./SettingsScreen";

const { modulesGet, settingsGet, settingsSet, overlaySet, USUAL, OVERLAY } =
  vi.hoisted(() => ({
    modulesGet: vi.fn(),
    settingsGet: vi.fn(),
    settingsSet: vi.fn(),
    overlaySet: vi.fn(),
    USUAL: {
      "afk.default_s": 180,
      "afk.browser_s": 300,
      "afk.game_s": 60,
      "afk.passive_cap_h": 3,
      "afk.trust_synthetic": false,
      "dashboard.order": [] as string[],
      "dashboard.hidden": [] as string[],
      "dashboard.show_seconds": false,
      "dashboard.block_number": "used",
      "dashboard.strip_span": "last",
      "dashboard.strip_height": "normal",
      "ui.layout": "classic",
      "privacy.incognito": "time_only",
    },
    OVERLAY: { enabled: true, opacity: 50 },
  }));
vi.mock("../api", async (importActual) => ({
  ...(await importActual<typeof import("../api")>()),
  modulesGet,
  settingsGet,
  settingsDefaults: () => Promise.resolve(USUAL),
  settingsSet,
  overlayGet: () =>
    Promise.resolve({
      settings: OVERLAY,
      defaults: { ...OVERLAY, opacity: 85 },
    }),
  overlaySet,
  appsList: () => new Promise(() => undefined),
  browserStatus: () => new Promise(() => undefined),
}));
vi.mock("./GeneralPage", () => ({ GeneralPage: () => <p>general page</p> }));
vi.mock("./ModulesPage", () => ({ ModulesPage: () => <p>modules page</p> }));
vi.mock("./AboutPage", () => ({ AboutPage: () => <p>about page</p> }));
vi.mock("./DataPage", () => ({ DataPage: () => <p>data page</p> }));
vi.mock("../modules/overlay/OverlayPage", () => ({
  OverlayPage: () => <p>overlay page</p>,
}));

const row = (key: string, in_effect = true): ModuleInfo => ({
  key,
  name: key,
  chosen: in_effect,
  in_effect,
  blocked_by: null,
});
const names = () =>
  within(screen.getByRole("navigation"))
    .getAllByRole("button")
    .map((b) => b.textContent);

async function open(rows: ModuleInfo[] | Error) {
  if (rows instanceof Error) modulesGet.mockRejectedValue(rows);
  else modulesGet.mockResolvedValue(rows);
  render(
    <ModulesProvider>
      <SettingsScreen />
    </ModulesProvider>,
  );
  await vi.waitFor(() => {
    expect(modulesGet).toHaveBeenCalled();
  });
  await Promise.resolve();
}

beforeEach(() => {
  settingsGet.mockResolvedValue(USUAL);
  settingsSet.mockResolvedValue(undefined);
  overlaySet.mockResolvedValue(undefined);
});
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

describe("SettingsScreen", () => {
  it("starts on General", async () => {
    await open([]);
    expect(screen.getByText("general page")).toBeTruthy();
    expect(screen.getByText("General").getAttribute("aria-current")).toBe(
      "page",
    );
  });

  it("lists Modules only when some module has a switch", async () => {
    await open([]);
    expect(names()).not.toContain("Modules");
    cleanup();
    await open([row("video")]);
    expect(await screen.findByText("Modules")).toBeTruthy();
  });

  it("keeps the other pages when the modules do not load", async () => {
    await open(new ApiError("unknown", "x"));
    expect(names()).toEqual([
      "General",
      "Dashboard",
      "Overlay",
      "Tracking",
      "Passive",
      "Background",
      "Data",
      "About",
    ]);
  });

  it("switches the page", async () => {
    await open([row("video")]);
    fireEvent.click(await screen.findByText("About"));
    expect(screen.getByText("about page")).toBeTruthy();
    expect(screen.queryByText("general page")).toBeNull();
    fireEvent.click(screen.getByText("Modules"));
    expect(screen.getByText("modules page")).toBeTruthy();
  });

  it("makes the Tracking page of the cards the modules bring", async () => {
    await open([row("browser")]);
    fireEvent.click(await screen.findByText("Tracking"));
    expect(screen.getByLabelText("Browser extension")).toBeTruthy();
    expect(screen.getByLabelText("Tracking")).toBeTruthy();
  });

  it("drops the card of a module that is off, at once", async () => {
    await open([row("browser", false)]);
    fireEvent.click(await screen.findByText("Tracking"));
    expect(screen.queryByLabelText("Browser extension")).toBeNull();
    expect(screen.getByLabelText("Tracking")).toBeTruthy();
  });
});

const search = (text: string) => {
  fireEvent.change(screen.getByRole("searchbox"), { target: { value: text } });
};

describe("Search in Settings (P.3)", () => {
  it("shows the rows of every page that hold the words, and they work", async () => {
    await open([]);
    search("tall mouse");
    fireEvent.click(await screen.findByRole("button", { name: "Tall" }));
    expect(settingsSet).toHaveBeenCalledWith({
      "dashboard.strip_height": "tall",
    });
    expect(screen.queryByText("AFK in games")).toBeNull();
  });

  it("opens the page of a result and leaves the search", async () => {
    await open([]);
    search("games");
    await screen.findByText(/AFK in/);
    fireEvent.click(screen.getByTitle("Open Passive"));
    expect(screen.getByRole<HTMLInputElement>("searchbox").value).toBe("");
    expect(screen.queryByText("general page")).toBeNull();
  });
});

describe("Settings that did not load", () => {
  it("are said once", async () => {
    settingsGet.mockRejectedValue(new ApiError("unknown", "no db"));
    await open([]);
    expect(await screen.findAllByText("no db")).toHaveLength(1);
  });
});

describe("Reset all (P.3)", () => {
  const ask = async () => {
    await open([]);
    fireEvent.click(screen.getByRole("button", { name: "Reset all…" }));
    return screen.findByRole("dialog");
  };

  it("names what is changed and stores only that; privacy stays", async () => {
    settingsGet.mockResolvedValue({
      ...USUAL,
      "afk.game_s": 90,
      "dashboard.order": ["games"],
      "privacy.incognito": "not_tracked",
    });
    const dialog = await ask();
    const named = within(dialog).getAllByRole("listitem");
    expect(named.map((li) => li.textContent)).toEqual([
      "Order of the blocks",
      "AFK in games",
      "Overlay: opacity",
    ]);
    fireEvent.click(within(dialog).getByRole("button", { name: "Reset all" }));
    await vi.waitFor(() => {
      expect(overlaySet).toHaveBeenCalledWith({ enabled: true, opacity: 85 });
    });
    expect(settingsSet).toHaveBeenCalledExactlyOnceWith({
      "dashboard.order": [],
      "afk.game_s": 60,
    });
  });
});
