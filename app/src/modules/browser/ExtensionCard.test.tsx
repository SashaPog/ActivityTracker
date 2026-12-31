// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { SettingsProvider } from "../../settings/SettingsStore";
import { BrowserExtensionCard } from "./ExtensionCard";

const api = vi.hoisted(() => ({
  browserStatus: vi.fn(() =>
    Promise.resolve({
      extension_id: "abc",
      app_version: "0.5.2",
      browsers: [
        {
          id: "chrome",
          name: "Chrome",
          state: "not_connected",
          ext_version: "0.5.1",
          last_message_ms: null,
          profiles: 1,
          incognito_allowed: null,
          host_registered: true,
        },
      ],
      register_error: "denied",
      extension_dir: "C:\\app\\browser-extension",
    }),
  ),
  browserReregister: vi.fn(() => Promise.resolve()),
  settingsGet: () => Promise.resolve({ "popup.show_seconds": true }),
  settingsDefaults: () => Promise.resolve({ "popup.show_seconds": true }),
  settingsSet: vi.fn(() => Promise.resolve()),
}));
vi.mock("../../api", async (importActual) => ({
  ...(await importActual<typeof import("../../api")>()),
  ...api,
}));

afterEach(cleanup);

const show = () =>
  render(
    <SettingsProvider>
      <BrowserExtensionCard />
    </SettingsProvider>,
  );

describe("BrowserExtensionCard", () => {
  it("asks to reload an old extension and shows a failed registration", async () => {
    show();
    expect(await screen.findByText(/is from another version/)).toBeDefined();
    expect(screen.getByText(/Last registration failed: denied/)).toBeDefined();
  });

  it("copies the folder's path, and says so if it could not", async () => {
    const writeText = vi.fn(() => Promise.resolve());
    vi.stubGlobal("navigator", { clipboard: { writeText } });
    show();
    const button = await screen.findByRole("button", { name: "Copy path" });
    fireEvent.click(button);
    await screen.findByText("Copied");
    expect(writeText).toHaveBeenCalledWith("C:\\app\\browser-extension");
    writeText.mockRejectedValueOnce(new Error("denied"));
    fireEvent.click(button);
    await screen.findByText(/^Not copied/);
    vi.unstubAllGlobals();
  });

  it("registers the native host again and saves the popup's seconds", async () => {
    show();
    fireEvent.click(
      await screen.findByRole("button", { name: "Re-register native host" }),
    );
    expect(await screen.findByText("Done.", { exact: false })).toBeDefined();
    fireEvent.click(screen.getByLabelText(/Show seconds in the popup/));
    expect(api.settingsSet).toHaveBeenCalledWith({
      "popup.show_seconds": false,
    });
  });
});
