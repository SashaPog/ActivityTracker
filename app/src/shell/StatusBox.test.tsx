// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { StatusBox } from "./StatusBox";

const api = vi.hoisted(() => ({
  trackingStatus: vi.fn(),
  trackingPause: vi.fn(() => Promise.resolve()),
  trackingResume: vi.fn(() => Promise.reject(new Error("no tracker"))),
  onTracking: vi.fn(() => Promise.resolve(() => undefined)),
  onLive: vi.fn(() => Promise.resolve(() => undefined)),
}));
vi.mock("../api", async (importActual) => ({
  ...(await importActual<typeof import("../api")>()),
  ...api,
}));

afterEach(cleanup);

describe("StatusBox", () => {
  it("pauses 15 minutes with the main button", async () => {
    api.trackingStatus.mockResolvedValue({
      paused: false,
      paused_until_ms: null,
    });
    render(<StatusBox />);
    expect((await screen.findByRole("status")).textContent).toBe("Tracking");
    fireEvent.click(screen.getByRole("button", { name: /^Pause 15/ }));
    expect(api.trackingPause).toHaveBeenCalledWith(15);
  });

  it("offers Resume while paused and says why it failed", async () => {
    api.trackingStatus.mockResolvedValue({
      paused: true,
      paused_until_ms: null,
    });
    const view = render(<StatusBox />);
    fireEvent.click(await screen.findByRole("button", { name: "Resume" }));
    expect(api.trackingResume).toHaveBeenCalled();
    await vi.waitFor(() => {
      expect(view.container.querySelector(".status-error")).not.toBeNull();
    });
  });
});
