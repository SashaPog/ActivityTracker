// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ApiError, type ModuleInfo } from "../api";
import { ModulesProvider } from "../shell/ModulesContext";
import { SettingsScreen } from "./SettingsScreen";

const modulesGet = vi.hoisted(() => vi.fn());
vi.mock("../api", async (importActual) => ({
  ...(await importActual<typeof import("../api")>()),
  modulesGet,
  settingsGet: () => new Promise(() => undefined),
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
const names = () => screen.getAllByRole("button").map((b) => b.textContent);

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
