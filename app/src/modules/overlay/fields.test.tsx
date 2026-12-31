// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { OverlaySettings, OverlayStatus } from "../../api";
import { HotkeyField } from "./HotkeyField";
import { SessionRule } from "./SessionRule";

afterEach(cleanup);

describe("HotkeyField", () => {
  const key = (code: string, ctrlKey = true) => ({
    key: code,
    code,
    ctrlKey,
    shiftKey: true,
  });

  it("takes a shortcut only while capturing, and Esc cancels", () => {
    const onChange = vi.fn();
    render(
      <HotkeyField hotkey="Ctrl+Shift+O" error={null} onChange={onChange} />,
    );
    const button = screen.getByRole("button");
    fireEvent.keyDown(button, key("KeyP"));
    fireEvent.click(button);
    fireEvent.keyDown(button, { key: "Escape", code: "Escape" });
    expect(button.textContent).toBe("Ctrl+Shift+O");
    fireEvent.click(button);
    fireEvent.keyDown(button, key("KeyP", false));
    expect(onChange).not.toHaveBeenCalled();
    fireEvent.keyDown(button, key("KeyP"));
    expect(onChange).toHaveBeenCalledExactlyOnceWith("Ctrl+Shift+P");
  });

  it("says why the hotkey does not work", () => {
    render(<HotkeyField hotkey="x" error="taken" onChange={vi.fn()} />);
    expect(screen.getByRole("alert").textContent).toBe("taken");
  });
});

describe("SessionRule", () => {
  const s = { session_rule: "keep", session_keep_min: 5 } as OverlaySettings;
  const status = { settings: s, defaults: s } as OverlayStatus;

  it("saves the rule and the minutes, kept within 1-30", () => {
    const save = vi.fn();
    render(<SessionRule status={status} save={save} />);
    fireEvent.change(screen.getByRole("combobox"), {
      target: { value: "restart" },
    });
    expect(save).toHaveBeenLastCalledWith({ ...s, session_rule: "restart" });
    fireEvent.change(screen.getByRole("spinbutton"), {
      target: { value: "90" },
    });
    expect(save).toHaveBeenLastCalledWith({ ...s, session_keep_min: 30 });
  });
});
