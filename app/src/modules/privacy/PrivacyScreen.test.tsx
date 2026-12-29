// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { PinStatus, PrivacyPage, RuleRequest } from "../../api";
import { RuleRequestContext } from "../../shell/useRuleRequest";
import { PrivacyScreen } from "./PrivacyScreen";

const mocks = vi.hoisted(() => ({
  pinStatus: vi.fn(),
  pinUnlock: vi.fn(),
  privacyGet: vi.fn(),
  privacyAdd: vi.fn(),
  privacyDelete: vi.fn(),
  privacyCovers: vi.fn(),
  privacySearch: vi.fn(),
  settingsGet: vi.fn(),
  privateModeGet: vi.fn(),
  privateModeSet: vi.fn(),
}));
vi.mock("../../api", async (importActual) => ({
  ...(await importActual<typeof import("../../api")>()),
  ...mocks,
}));

const status = (unlocked: boolean): PinStatus => ({
  has_pin: true,
  unlocked,
  locked_until_ms: null,
  detailed_requires_pin: false,
});
const page = (locked: boolean): PrivacyPage => ({
  locked,
  aliases: [],
  rules: locked
    ? []
    : [
        {
          id: 7,
          match_type: "domain",
          pattern: "reddit.com",
          level: "alias",
          alias: "Reading",
          record_duration: false,
          keep_name: null,
        },
      ],
});

beforeEach(() => {
  mocks.pinStatus.mockResolvedValue(status(true));
  mocks.privacyGet.mockResolvedValue(page(false));
  mocks.privacyAdd.mockResolvedValue(3);
  mocks.privacyDelete.mockResolvedValue(undefined);
  mocks.privateModeGet.mockResolvedValue(true);
  mocks.privacyCovers.mockResolvedValue(0);
  mocks.settingsGet.mockResolvedValue({ "privacy.incognito": "time_only" });
});
afterEach(() => {
  cleanup();
  vi.clearAllMocks();
});

describe("PrivacyScreen", () => {
  it("hides the rules while locked, and still adds one", async () => {
    mocks.pinStatus.mockResolvedValue(status(false));
    mocks.privacyGet.mockResolvedValue(page(true));
    render(<PrivacyScreen />);
    fireEvent.click(await screen.findByText("Add a rule"));
    expect(screen.queryByText("reddit.com")).toBeNull();
    fireEvent.change(screen.getByLabelText("Pattern"), {
      target: { value: "example.com" },
    });
    fireEvent.change(screen.getByLabelText(/^Shown as/), {
      target: { value: "Reading" },
    });
    fireEvent.click(screen.getByText("Save"));
    await screen.findByText("Also changed 3 recorded entries.");
    expect(mocks.privacyAdd).toHaveBeenCalledWith(
      expect.objectContaining({
        match_type: "domain",
        pattern: "example.com",
        level: "alias",
        alias: "Reading",
      }),
      true,
    );
  });

  it("asks before a rule is deleted", async () => {
    render(<PrivacyScreen />);
    fireEvent.click(await screen.findByLabelText("Delete reddit.com"));
    expect(mocks.privacyDelete).not.toHaveBeenCalled();
    fireEvent.click(screen.getByText("Delete", { selector: ".primary" }));
    await vi.waitFor(() => {
      expect(mocks.privacyDelete).toHaveBeenCalledWith(7, false);
    });
  });

  it("can give an alias's past time back on deletion", async () => {
    mocks.privacyDelete.mockResolvedValue(4);
    render(<PrivacyScreen />);
    fireEvent.click(await screen.findByLabelText("Delete reddit.com"));
    fireEvent.click(screen.getByLabelText(/Give its past time back/));
    fireEvent.click(screen.getByText("Delete", { selector: ".primary" }));
    await screen.findByText("Gave 4 recorded entries back to the site.");
    expect(mocks.privacyDelete).toHaveBeenCalledWith(7, true);
  });

  it("says why a PIN was refused", async () => {
    mocks.pinStatus.mockResolvedValue(status(false));
    mocks.privacyGet.mockResolvedValue(page(true));
    mocks.pinUnlock.mockResolvedValue(status(false));
    render(<PrivacyScreen />);
    fireEvent.click(await screen.findByText("Enter PIN"));
    fireEvent.change(screen.getByLabelText("PIN"), {
      target: { value: "0000" },
    });
    fireEvent.click(screen.getByText("Unlock"));
    await screen.findByText("Wrong PIN.");
  });

  it("asks for the PIN to turn private mode off", async () => {
    const { ApiError } = await import("../../api");
    mocks.privateModeSet.mockRejectedValue(new ApiError("pin_required", "no"));
    render(<PrivacyScreen />);
    const box = await screen.findByRole<HTMLInputElement>("checkbox", {
      name: /Private mode/,
    });
    await vi.waitFor(() => {
      expect(box.checked).toBe(true);
    });
    fireEvent.click(box);
    await screen.findByText("Turning private mode off needs your PIN.");
  });

  const asked = (request: RuleRequest) => (
    <RuleRequestContext value={{ request, done: () => undefined }}>
      <PrivacyScreen />
    </RuleRequestContext>
  );

  it("opens a new rule for the asked site", async () => {
    render(asked({ rule_id: null, pattern: "*.reddit.com" }));
    const field = await screen.findByLabelText<HTMLInputElement>("Pattern");
    expect(field.value).toBe("*.reddit.com");
    expect(screen.queryByText("Delete rule…")).toBeNull();
  });

  it("opens the rule a site is under, to change or delete it", async () => {
    render(asked({ rule_id: 7, pattern: "*.reddit.com" }));
    fireEvent.click(await screen.findByText("Delete rule…"));
    screen.getByLabelText(/Give its past time back/);
  });

  it("asks for the PIN before a hidden rule is shown", async () => {
    mocks.pinStatus.mockResolvedValue(status(false));
    mocks.privacyGet.mockResolvedValue(page(true));
    render(asked({ rule_id: 7, pattern: "*.reddit.com" }));
    await screen.findByLabelText("PIN");
    expect(screen.queryByLabelText("Pattern")).toBeNull();
  });
});
