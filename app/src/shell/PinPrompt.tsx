import { useState, type SyntheticEvent } from "react";
import { pinUnlock, toApiError } from "../api";
import { Dialog, DialogActions } from "./Dialog";
import { PinInput } from "./PinInput";
import { refusal } from "./pinText";

/** Asks for the PIN; `onUnlocked` once it was right. */
export function PinPrompt(props: {
  reason: string;
  onUnlocked: () => void;
  onClose: () => void;
}) {
  const { reason, onUnlocked, onClose } = props;
  const [pin, setPin] = useState("");
  const [error, setError] = useState<string | null>(null);
  const submit = (e: SyntheticEvent) => {
    e.preventDefault();
    pinUnlock(pin).then(
      (status) => {
        if (status.unlocked) {
          onUnlocked();
          return;
        }
        setPin("");
        setError(refusal(status));
      },
      (failed: unknown) => {
        setError(toApiError(failed).message);
      },
    );
  };
  return (
    <Dialog title="Enter the PIN" onClose={onClose}>
      <form onSubmit={submit}>
        <p className="settings-note">{reason}</p>
        <PinInput label="PIN" value={pin} onChange={setPin} autoFocus />
        {error && <p className="error">{error}</p>}
        <DialogActions action="Unlock" onClose={onClose} />
      </form>
    </Dialog>
  );
}
