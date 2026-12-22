// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ApiError, type ModuleInfo } from "../api";
import { SettingsScreen } from "./SettingsScreen";

const modulesGet = vi.hoisted(() => vi.fn());
vi.mock("../api", async (importActual) => ({
  ...(await importActual<typeof import("../api")>()),
  modulesGet,
}));
vi.mock("./GeneralPage", () => ({ GeneralPage: () => <p>general page</p> }));
vi.mock("./ModulesPage", () => ({ ModulesPage: () => <p>modules page</p> }));
vi.mock("./AboutPage", () => ({ AboutPage: () => <p>about page</p> }));

const video: ModuleInfo = {
  key: "video",
  name: "Video",
  chosen: true,
  in_effect: true,
  blocked_by: null,
};
const names = () => screen.getAllByRole("button").map((b) => b.textContent);

afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

describe("SettingsScreen", () => {
  it("starts on General", async () => {
    modulesGet.mockResolvedValue([]);
    render(<SettingsScreen />);
    expect(await screen.findByText("general page")).toBeTruthy();
    expect(screen.getByText("General").getAttribute("aria-current")).toBe(
      "page",
    );
  });

  it("lists Modules only when some module has a switch", async () => {
    modulesGet.mockResolvedValue([]);
    const { unmount } = render(<SettingsScreen />);
    await vi.waitFor(() => {
      expect(modulesGet).toHaveBeenCalled();
    });
    expect(names()).not.toContain("Modules");
    unmount();
    modulesGet.mockResolvedValue([video]);
    render(<SettingsScreen />);
    expect(await screen.findByText("Modules")).toBeTruthy();
  });

  it("keeps the other pages when the modules do not load", async () => {
    modulesGet.mockRejectedValue(new ApiError("unknown", "x"));
    render(<SettingsScreen />);
    await vi.waitFor(() => {
      expect(modulesGet).toHaveBeenCalled();
    });
    expect(names()).toEqual([
      "General",
      "Overlay",
      "Tracking",
      "Data",
      "About",
    ]);
  });

  it("switches the page", async () => {
    modulesGet.mockResolvedValue([video]);
    render(<SettingsScreen />);
    fireEvent.click(await screen.findByText("About"));
    expect(screen.getByText("about page")).toBeTruthy();
    expect(screen.queryByText("general page")).toBeNull();
    fireEvent.click(screen.getByText("Modules"));
    expect(screen.getByText("modules page")).toBeTruthy();
  });
});
