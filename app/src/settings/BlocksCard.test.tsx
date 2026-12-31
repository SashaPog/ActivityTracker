// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { ModulesProvider } from "../shell/ModulesContext";
import { BlocksCard } from "./BlocksCard";
import { SettingsProvider } from "./SettingsStore";

const api = vi.hoisted(() => ({
  settingsGet: vi.fn(),
  settingsDefaults: vi.fn(),
  settingsSet: vi.fn(),
  modulesGet: () => Promise.resolve([]),
}));
vi.mock("../api", async (importActual) => ({
  ...(await importActual<typeof import("../api")>()),
  ...api,
}));

const USUAL = {
  "ui.layout": "classic",
  "dashboard.order": [] as string[],
  "dashboard.hidden": [] as string[],
};

beforeEach(() => {
  api.settingsGet.mockResolvedValue(USUAL);
  api.settingsDefaults.mockResolvedValue(USUAL);
  api.settingsSet.mockReset().mockResolvedValue(undefined);
});
afterEach(cleanup);

const show = () =>
  render(
    <ModulesProvider>
      <SettingsProvider>
        <BlocksCard />
      </SettingsProvider>
    </ModulesProvider>,
  );

const texts = () => screen.getAllByRole("listitem").map((li) => li.textContent);

it("hides a block and shows it again", async () => {
  show();
  const games = await screen.findByRole<HTMLInputElement>("checkbox", {
    name: "Games",
  });
  fireEvent.click(games);
  expect(api.settingsSet).toHaveBeenLastCalledWith({
    "dashboard.hidden": ["games"],
  });
  await vi.waitFor(() => {
    expect(games.checked).toBe(false);
  });
  fireEvent.click(games);
  expect(api.settingsSet).toHaveBeenLastCalledWith({ "dashboard.hidden": [] });
});

it("moves a block, and Reset takes the order back", async () => {
  show();
  fireEvent.click(await screen.findByRole("button", { name: "Move Games up" }));
  await screen.findByRole("button", { name: "Reset the blocks" });
  const at = (name: string) => texts().indexOf(`${name}↑↓`);
  expect(at("Games")).toBeGreaterThan(0);
  expect(at("Games")).toBeLessThan(at("Browser"));
  fireEvent.click(screen.getByRole("button", { name: "Reset the blocks" }));
  expect(api.settingsSet).toHaveBeenLastCalledWith({ "dashboard.order": [] });
});

it("cannot hide or move the time at the PC", async () => {
  show();
  await screen.findByRole("checkbox", { name: "Games" });
  expect(screen.queryByLabelText(/Time at the PC/)).toBeNull();
  expect(texts()[0]).toBe("Time at the PCAlways first");
});
