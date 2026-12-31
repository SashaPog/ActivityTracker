import { useState } from "react";
import { hotkeyFromEvent } from "../../overlay/view";
import { SettingRow } from "../../settings/SettingRow";

/** The overlay's hotkey: click, then press the new shortcut (Esc cancels). */
export function HotkeyField(props: {
  hotkey: string;
  /** Why the hotkey could not be registered, if so. */
  error: string | null;
  onChange: (hotkey: string) => void;
  onReset?: () => void;
}) {
  const { hotkey, error, onChange } = props;
  const [capturing, setCapturing] = useState(false);

  const onKeyDown = (e: React.KeyboardEvent) => {
    if (!capturing) return;
    e.preventDefault();
    if (e.key === "Escape") {
      setCapturing(false);
      return;
    }
    const hk = hotkeyFromEvent(e);
    if (hk) {
      setCapturing(false);
      onChange(hk);
    }
  };

  return (
    <>
      <SettingRow
        label="Hotkey"
        onReset={props.onReset}
        hint={
          capturing
            ? "Ctrl, Alt or Win plus a letter, digit or F-key. Esc cancels."
            : "Click to change."
        }
      >
        <button
          type="button"
          className="control hotkey"
          aria-pressed={capturing}
          onClick={() => {
            setCapturing(!capturing);
          }}
          onKeyDown={onKeyDown}
          onBlur={() => {
            setCapturing(false);
          }}
        >
          {capturing ? "Press a shortcut…" : hotkey}
        </button>
      </SettingRow>
      {error && (
        <p className="settings-warning" role="alert">
          {error}
        </p>
      )}
    </>
  );
}
