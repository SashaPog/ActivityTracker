// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { PassiveCard } from "./PassiveCard";
import { SettingsProvider } from "./SettingsStore";

const api = vi.hoisted(() => ({
  settingsGet: vi.fn(() =>
    Promise.resolve({
      "afk.default_s": 180,
      "afk.browser_s": 300,
      "afk.game_s": 60,
      "afk.passive_cap_h": 3,
      "afk.trust_synthetic": false,
    }),
  ),
  settingsDefaults: () => new Promise(() => undefined),
  settingsSet: vi.fn(() => Promise.resolve()),
}));
vi.mock("../api", async (importActual) => ({
  ...(await importActual<typeof import("../api")>()),
  ...api,
}));

afterEach(cleanup);

describe("PassiveCard", () => {
  it("saves a limit of a kind and the passive limit", async () => {
    render(
      <SettingsProvider>
        <PassiveCard />
      </SettingsProvider>,
    );
    const browsers = await screen.findByLabelText(
      "AFK in browsers: idle after, seconds",
    );
    fireEvent.change(browsers, { target: { value: "600" } });
    fireEvent.blur(browsers);
    expect(api.settingsSet).toHaveBeenCalledWith({ "afk.browser_s": 600 });
    const cap = screen.getByLabelText(/Passive limit/);
    fireEvent.change(cap, { target: { value: "99" } });
    expect(api.settingsSet).toHaveBeenCalledWith({ "afk.passive_cap_h": 24 });
  });
});
