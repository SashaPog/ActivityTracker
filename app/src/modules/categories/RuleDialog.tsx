import { useState, type SyntheticEvent } from "react";
import {
  categoriesChange,
  type CategoriesPage,
  type CategoryChange,
  type CategoryRuleDraft,
} from "../../api";
import { useSave } from "../../settings/pageState";
import { SwitchRow } from "../../settings/SwitchRow";
import { Dialog, DialogActions } from "../../shell/Dialog";
import { PreviewList } from "./PreviewList";
import { ActionFields, ConditionFields } from "./RuleFields";
import { isComplete } from "./rules";
import { RuleSearch } from "./RuleSearch";

/** Adds a rule (`id` null) or changes one, with what that would move. */
export function RuleDialog(props: {
  start: CategoryRuleDraft;
  page: CategoriesPage;
  onDone: () => void;
  onClose: () => void;
}) {
  const { start, page, onDone, onClose } = props;
  const [rule, setRule] = useState(start);
  const { error, save } = useSave();
  const set = (changes: Partial<CategoryRuleDraft>) => {
    setRule((r) => ({ ...r, ...changes }));
  };
  const change: CategoryChange = { kind: "save_rule", rule };
  const submit = (e: SyntheticEvent) => {
    e.preventDefault();
    save(categoriesChange(change), onDone);
  };
  return (
    <Dialog
      title={start.id === null ? "New rule" : "Edit rule"}
      onClose={onClose}
    >
      <form onSubmit={submit}>
        {start.id === null && <RuleSearch page={page} onPick={set} />}
        <ConditionFields rule={rule} onChange={set} />
        <ActionFields rule={rule} onChange={set} page={page} />
        <SwitchRow
          label="The rule is on"
          checked={rule.enabled}
          onChange={(enabled) => {
            set({ enabled });
          }}
        />
        <PreviewList change={isComplete(rule) ? change : null} page={page} />
        {error && <p className="error">{error}</p>}
        <DialogActions action="Save" onClose={onClose} />
      </form>
    </Dialog>
  );
}
