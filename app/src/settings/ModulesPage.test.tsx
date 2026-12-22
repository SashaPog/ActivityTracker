// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ApiError, type ModuleInfo } from "../api";
import { ModulesPage } from "./ModulesPage";

const modulesSet = vi.hoisted(() => vi.fn());
vi.mock("../api", async (importActual) => ({
  ...(await importActual<typeof import("../api")>()),
  modulesSet,
}));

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
    render(
      <ModulesPage
        modules={[
          mod("video"),
          mod("sound", { in_effect: false, blocked_by: "Video" }),
        ]}
        onChange={() => undefined}
      />,
    );
    expect(screen.getAllByRole("checkbox")).toHaveLength(2);
    expect(screen.getByText(/it needs Video/)).toBeTruthy();
  });

  it("sends the switch and hands the new list to the parent", async () => {
    const next = [mod("video", { chosen: false, in_effect: false })];
    modulesSet.mockResolvedValue(next);
    const onChange = vi.fn();
    render(<ModulesPage modules={[mod("video")]} onChange={onChange} />);
    fireEvent.click(screen.getByLabelText(/VIDEO/));
    expect(modulesSet).toHaveBeenCalledWith("video", false);
    await vi.waitFor(() => {
      expect(onChange).toHaveBeenCalledWith(next);
    });
  });

  it("shows the error of a failed switch", async () => {
    modulesSet.mockRejectedValue(new ApiError("unknown", "cannot stop"));
    render(<ModulesPage modules={[mod("video")]} onChange={() => undefined} />);
    fireEvent.click(screen.getByLabelText(/VIDEO/));
    expect(await screen.findByText("cannot stop")).toBeTruthy();
  });
});
