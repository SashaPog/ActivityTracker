import { useState } from "react";
import { hotkeyFromEvent } from "../../overlay/view";

/** The overlay's hotkey: click, then press the new shortcut (Esc cancels). */
export function HotkeyField(props: {
  hotkey: string;
  /** Why the hotkey could not be registered, if so. */
  error: string | null;
  onChange: (hotkey: string) => void;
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
    <div className="settings-field">
      <span className="settings-label">Hotkey</span>
      <div className="settings-inline">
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
        <span className="settings-hint">
          {capturing
            ? "Ctrl, Alt or Win plus a letter, digit or F-key. Esc cancels."
            : "Click to change."}
        </span>
      </div>
      {error && (
        <p className="settings-warning" role="alert">
          {error}
        </p>
      )}
    </div>
  );
}
