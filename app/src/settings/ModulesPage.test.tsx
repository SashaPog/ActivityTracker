// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ApiError, type ModuleInfo } from "../api";
import { ModulesPage } from "./ModulesPage";

const { modulesSet, state } = vi.hoisted(() => ({
  modulesSet: vi.fn(),
  state: { modules: [] as ModuleInfo[], setModules: vi.fn() },
}));
vi.mock("../shell/ModulesContext", () => ({ useModules: () => state }));
vi.mock("../api", async (importActual) => ({
  ...(await importActual<typeof import("../api")>()),
  modulesSet,
}));

const show = (modules: ModuleInfo[]) => {
  state.modules = modules;
  return render(<ModulesPage />);
};

const mod = (key: string, over: Partial<ModuleInfo> = {}): ModuleInfo => ({
  key,
  name: key.toUpperCase(),
  chosen: true,
  in_effect: true,
  blocked_by: null,
  ...over,
});

afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

describe("ModulesPage", () => {
  it("lists a switch per module with the reason of a blocked one", () => {
    show([
      mod("video"),
      mod("sound", { in_effect: false, blocked_by: "Video" }),
    ]);
    expect(screen.getAllByRole("checkbox")).toHaveLength(2);
    expect(screen.getByText(/it needs Video/)).toBeTruthy();
  });

  it("sends the switch and hands the new list to the parent", async () => {
    const next = [mod("video", { chosen: false, in_effect: false })];
    modulesSet.mockResolvedValue(next);
    show([mod("video")]);
    fireEvent.click(screen.getByLabelText(/VIDEO/));
    expect(modulesSet).toHaveBeenCalledWith("video", false);
    await vi.waitFor(() => {
      expect(state.setModules).toHaveBeenCalledWith(next);
    });
  });

  it("shows the error of a failed switch", async () => {
    modulesSet.mockRejectedValue(new ApiError("unknown", "cannot stop"));
    show([mod("video")]);
    fireEvent.click(screen.getByLabelText(/VIDEO/));
    expect(await screen.findByText("cannot stop")).toBeTruthy();
  });
});
