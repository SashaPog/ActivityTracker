import { useState, type SyntheticEvent } from "react";
import {
  categoriesChange,
  type CategoriesPage,
  type CategoryChange,
  type CategoryRuleDraft,
} from "../../api";
import { formatDuration } from "../../format";
import { useSave } from "../../settings/pageState";
import { SwitchRow } from "../../settings/SwitchRow";
import { Dialog, DialogActions } from "../../shell/Dialog";
import { PreviewList } from "./PreviewList";
import { ActionFields, ConditionFields } from "./RuleFields";
import { isComplete, ruleSentence } from "./rules";
import { RuleSearch } from "./RuleSearch";

/** Adds a rule (`id` null) or changes one, with what that would move. */
export function RuleDialog(props: {
  start: CategoryRuleDraft;
  periodMs?: number | undefined;
  page: CategoriesPage;
  onDone: () => void;
  onClose: () => void;
}) {
  const { start, periodMs, page, onDone, onClose } = props;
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
      title={start.id === null ? "Add rule" : "Edit rule"}
      onClose={onClose}
    >
      <form onSubmit={submit}>
        {start.id === null && <RuleSearch page={page} onPick={set} />}
        <fieldset className="cats-part">
          <legend>When it is</legend>
          <ConditionFields rule={rule} onChange={set} />
        </fieldset>
        <fieldset className="cats-part">
          <legend>Count it as</legend>
          <ActionFields rule={rule} onChange={set} page={page} />
        </fieldset>
        <SwitchRow
          label="The rule is on"
          checked={rule.enabled}
          onChange={(enabled) => {
            set({ enabled });
          }}
        />
        <p className="cats-sentence">{ruleSentence(page, rule)}</p>
        {periodMs !== undefined && (
          <p className="settings-note">
            In the chosen period: {formatDuration(periodMs)}.
          </p>
        )}
        <PreviewList change={isComplete(rule) ? change : null} page={page} />
        {error && <p className="error">{error}</p>}
        <DialogActions action="Save" onClose={onClose} />
      </form>
    </Dialog>
  );
}
