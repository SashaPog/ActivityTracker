import { useState, type SyntheticEvent } from "react";
import { privacyAdd, privacyUpdate, type RuleInput } from "../../api";
import { useSave } from "../../settings/pageState";
import { Dialog, DialogActions } from "../../shell/Dialog";
import { HistorySearch } from "./HistorySearch";
import { LevelFields, TargetFields } from "./RuleFields";
import { Storing } from "./Storing";
import type { Keeps } from "./rules";

/** A rule to change (`id`) or to add, as the form starts. */
export interface Editing {
  id: number | null;
  rule: RuleInput & Keeps;
}

/**
 * Adds or changes a rule. `onSaved` gets the number of recorded entries
 * that were converted.
 */
export function RuleForm(props: {
  editing: Editing;
  names: readonly string[];
  onSaved: (converted: number) => void;
  onClose: () => void;
  /** Only of a stored rule. */
  onDelete?: () => void;
}) {
  const { editing, names, onSaved, onClose, onDelete } = props;
  const [rule, setRule] = useState(editing.rule);
  const [applyPast, setApplyPast] = useState(true);
  const { error, save } = useSave();
  const change = (changes: Partial<RuleInput & Keeps>) => {
    setRule((r) => ({ ...r, ...changes }));
  };
  const submit = (e: SyntheticEvent) => {
    e.preventDefault();
    if (editing.id === null) save(privacyAdd(rule, applyPast), onSaved);
    else
      save(privacyUpdate(editing.id, rule), () => {
        onSaved(0);
      });
  };
  const isNew = editing.id === null;
  return (
    <Dialog title={isNew ? "Add rule" : "Edit rule"} onClose={onClose}>
      <form onSubmit={submit}>
        {isNew && (
          <HistorySearch
            onPick={(f) => {
              change(f);
            }}
          />
        )}
        <TargetFields rule={rule} onChange={change} />
        <LevelFields rule={rule} onChange={change} names={names} />
        <Storing
          rule={rule}
          isNew={isNew}
          applyPast={applyPast}
          onApplyPast={setApplyPast}
          onChange={change}
        />
        {error && <p className="error">{error}</p>}
        {onDelete && (
          <button type="button" className="control" onClick={onDelete}>
            Delete rule…
          </button>
        )}
        <DialogActions action="Save" onClose={onClose} />
      </form>
    </Dialog>
  );
}
