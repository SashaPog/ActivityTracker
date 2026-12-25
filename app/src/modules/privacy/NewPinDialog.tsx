import { useState, type SyntheticEvent } from "react";
import { pinSet, type PinStatus } from "../../api";
import { useSave } from "../../settings/pageState";
import { Dialog, DialogActions } from "../../shell/Dialog";
import { PinInput } from "../../shell/PinInput";
import { newPinProblem } from "../../shell/pinText";

function Digits(props: {
  label: string;
  value: string;
  onChange: (value: string) => void;
}) {
  return (
    <label className="settings-field">
      <span className="settings-label">{props.label}</span>
      <PinInput {...props} />
    </label>
  );
}

/** Sets the first PIN or a new one. */
export function NewPinDialog(props: {
  title: string;
  onSaved: (status: PinStatus) => void;
  onClose: () => void;
}) {
  const { title, onSaved, onClose } = props;
  const [pin, setPin] = useState("");
  const [again, setAgain] = useState("");
  const { error, save, setError } = useSave();
  const submit = (e: SyntheticEvent) => {
    e.preventDefault();
    const problem = newPinProblem(pin, again);
    if (problem === null) save(pinSet(pin), onSaved);
    else setError(problem);
  };
  return (
    <Dialog title={title} onClose={onClose}>
      <form onSubmit={submit}>
        <Digits label="New PIN (4–8 digits)" value={pin} onChange={setPin} />
        <Digits label="Again" value={again} onChange={setAgain} />
        <p className="settings-note">
          There is no recovery by email: nothing leaves this PC. A forgotten PIN
          can only be reset, which removes all rules.
        </p>
        {error && <p className="error">{error}</p>}
        <DialogActions action="Save" onClose={onClose} />
      </form>
    </Dialog>
  );
}
