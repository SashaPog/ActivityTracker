import { useState } from "react";
import {
  pinRemove,
  pinReset,
  privacyDelete,
  type PrivacyRule,
} from "../../api";
import { useSave } from "../../settings/pageState";
import { SwitchRow } from "../../settings/SwitchRow";
import { PinPrompt } from "../../shell/PinPrompt";
import { Confirm } from "./Confirm";
import { NewPinDialog } from "./NewPinDialog";
import { RuleForm, type Editing } from "./RuleForm";
import { canRestore, deleteEffect, restoredNote } from "./rules";

/** The one box that is open over the screen. */
export type Open =
  | { box: "rule"; editing: Editing }
  | { box: "delete"; rule: PrivacyRule }
  | { box: "remove" | "reset" }
  | { box: "unlock" | "set" };

const RESET_TEXT =
  "This removes the PIN and every privacy rule. What they hid is recorded as " +
  "usual from now on. Past Hidden time stays under its cover name: its real " +
  "names are gone for good.";

type Asked = Extract<Open, { box: "delete" | "remove" | "reset" }>;

/** What is asked; `restore` is the delete box's choice. */
function question(open: Asked, restore: boolean) {
  switch (open.box) {
    case "delete":
      return {
        title: "Delete this rule?",
        text: `${open.rule.pattern}: ${deleteEffect(open.rule)}`,
        action: "Delete",
        run: () => privacyDelete(open.rule.id, restore),
      };
    case "remove":
      return {
        title: "Remove the PIN?",
        text: "Anyone at this PC can then see the rules and Hidden time.",
        action: "Remove",
        run: () => pinRemove(),
      };
    case "reset":
      return {
        title: "Reset the PIN?",
        text: RESET_TEXT,
        action: "Reset",
        run: () => pinReset(),
      };
  }
}

/** A question, its action, and why the action failed. */
function Ask(props: {
  open: Asked;
  onDone: (note: string | null) => void;
  onClose: () => void;
}) {
  const { open, onDone, onClose } = props;
  const { error, save } = useSave();
  const [restore, setRestore] = useState(false);
  const { title, text, action, run } = question(open, restore);
  return (
    <Confirm
      title={title}
      text={error === null ? text : `${text} Failed: ${error}`}
      action={action}
      onYes={() => {
        save<unknown>(run(), (result) => {
          onDone(restore ? restoredNote(Number(result)) : null);
        });
      }}
      onClose={onClose}
    >
      {open.box === "delete" && canRestore(open.rule) && (
        <SwitchRow
          label="Give its past time back to the site"
          hint="Titles and pages that an alias removed do not come back."
          checked={restore}
          onChange={setRestore}
        />
      )}
    </Confirm>
  );
}

/** From the edit box to "Delete this rule?"; none for a new rule. */
function deleteFrom(editing: Editing, show: (open: Open) => void) {
  const { id, rule } = editing;
  if (id === null) return undefined;
  return () => {
    show({ box: "delete", rule: { id, ...rule } });
  };
}

export function PrivacyDialogs(props: {
  open: Open;
  names: readonly string[];
  hasPin: boolean;
  /** Something changed, with what to say about it. */
  onDone: (note: string | null) => void;
  onClose: () => void;
  /** Another box in place of this one. */
  onShow: (open: Open) => void;
}) {
  const { open, names, hasPin, onDone, onClose, onShow } = props;
  const done = () => {
    onDone(null);
  };
  switch (open.box) {
    case "rule":
      return (
        <RuleForm
          editing={open.editing}
          names={names}
          onSaved={(n) => {
            onDone(
              n > 0 ? `Also changed ${String(n)} recorded entries.` : null,
            );
          }}
          onClose={onClose}
          onDelete={deleteFrom(open.editing, onShow)}
        />
      );
    case "unlock":
      return (
        <PinPrompt
          reason="The privacy rules are behind your PIN."
          onUnlocked={done}
          onClose={onClose}
        />
      );
    case "set":
      return (
        <NewPinDialog
          title={hasPin ? "Change PIN" : "Set a PIN"}
          onSaved={done}
          onClose={onClose}
        />
      );
    default:
      return <Ask open={open} onDone={onDone} onClose={onClose} />;
  }
}
