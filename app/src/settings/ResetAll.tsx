import { useState } from "react";
import { overlayGet, overlaySet } from "../api";
import { Dialog, DialogActions } from "../shell/Dialog";
import { changedKeys, defaultsOf } from "./changed";
import { NAMES, OVERLAY_NAMES } from "./names";
import { usePage, useSave } from "./pageState";
import { useSettingsStore } from "./SettingsStore";

/** Names what goes back to the default, and asks. */
function ResetDialog(props: { onClose: () => void; onDone: () => void }) {
  const { onClose, onDone } = props;
  const { settings, defaults, change } = useSettingsStore();
  const overlay = usePage(overlayGet).value;
  const { error, save } = useSave();
  if (settings === null || defaults === null || overlay === null) return null;
  const keys = changedKeys(settings, defaults, NAMES);
  const ofOverlay = changedKeys(
    overlay.settings,
    overlay.defaults,
    OVERLAY_NAMES,
  );
  const names = [
    ...keys.map((k) => NAMES[k]),
    ...ofOverlay.map((k) => OVERLAY_NAMES[k]),
  ];
  const reset = async () => {
    await change(defaultsOf(defaults, keys));
    if (ofOverlay.length > 0)
      await overlaySet({
        ...overlay.settings,
        ...defaultsOf(overlay.defaults, ofOverlay),
      });
  };
  if (names.length === 0)
    return (
      <Dialog title="Nothing to reset" onClose={onClose}>
        <p>Every setting is as it was after the install.</p>
        <div className="dialog-actions">
          <button type="button" className="control" onClick={onClose}>
            Close
          </button>
        </div>
      </Dialog>
    );
  return (
    <Dialog title="Reset all settings?" onClose={onClose}>
      <form
        onSubmit={(e) => {
          e.preventDefault();
          save(reset(), onDone);
        }}
      >
        <p>Back to the default:</p>
        <ul className="settings-reset-list">
          {names.map((name) => (
            <li key={name}>{name}</li>
          ))}
        </ul>
        <p className="settings-note">
          Your history, categories, rules, lists and privacy with its PIN stay.
          Modules and the overlay stay on or off as they are.
        </p>
        {error && <p className="error">{error}</p>}
        <DialogActions action="Reset all" onClose={onClose} careful />
      </form>
    </Dialog>
  );
}

/** "Reset all…" in the header of Settings. */
export function ResetAll({ onDone }: { onDone: () => void }) {
  const [asking, setAsking] = useState(false);
  const close = () => {
    setAsking(false);
  };
  return (
    <>
      <button
        type="button"
        className="control"
        aria-haspopup="dialog"
        onClick={() => {
          setAsking(true);
        }}
      >
        Reset all…
      </button>
      {asking && (
        <ResetDialog
          onClose={close}
          onDone={() => {
            close();
            onDone();
          }}
        />
      )}
    </>
  );
}
