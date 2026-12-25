import type { PrivacyRule } from "../../api";
import { LEVEL_LABELS, neverRecorded, TYPE_LABELS } from "./rules";
import { TestBox } from "./TestBox";

export interface RuleActions {
  onEdit: (rule: PrivacyRule) => void;
  onDelete: (rule: PrivacyRule) => void;
}

/** The buttons of one rule. */
function RowButtons({
  rule,
  onEdit,
  onDelete,
}: RuleActions & { rule: PrivacyRule }) {
  return (
    <span className="privacy-buttons">
      <button
        type="button"
        className="control"
        aria-label={`Edit ${rule.pattern}`}
        onClick={() => {
          onEdit(rule);
        }}
      >
        Edit
      </button>
      <button
        type="button"
        className="control"
        aria-label={`Delete ${rule.pattern}`}
        onClick={() => {
          onDelete(rule);
        }}
      >
        Delete
      </button>
    </span>
  );
}

function detail(rule: PrivacyRule): string {
  if (rule.level === "ignore")
    return rule.record_duration ? "kept as Private time" : "not recorded";
  return rule.alias === null ? "" : `shown as “${rule.alias}”`;
}

/** The rules, without those of the apps never recorded. */
export function RulesCard(
  props: RuleActions & { rules: PrivacyRule[]; onAdd: () => void },
) {
  const { rules, onAdd, onEdit, onDelete } = props;
  const shown = rules.filter((r) => !neverRecorded(r));
  return (
    <section className="card settings-card" aria-label="Rules">
      <div className="privacy-head">
        <h2>Rules</h2>
        <button type="button" className="control primary" onClick={onAdd}>
          Add rule
        </button>
      </div>
      <p className="settings-note">
        The most specific wins: address, site, title, app; then Ignore, Alias,
        Hidden.
      </p>
      <TestBox />
      {shown.length === 0 && <p className="settings-note">No rules yet.</p>}
      <ul className="privacy-list">
        {shown.map((r) => (
          <li key={r.id}>
            <span className="settings-hint">{TYPE_LABELS[r.match_type]}</span>
            <span className="privacy-pattern">{r.pattern}</span>
            <span>{LEVEL_LABELS[r.level]}</span>
            <span className="settings-hint">{detail(r)}</span>
            <RowButtons rule={r} onEdit={onEdit} onDelete={onDelete} />
          </li>
        ))}
      </ul>
    </section>
  );
}

export function NeverRecordedCard(props: {
  rules: PrivacyRule[];
  onAdd: () => void;
  onDelete: (rule: PrivacyRule) => void;
}) {
  const { rules, onAdd, onDelete } = props;
  const apps = rules.filter(neverRecorded);
  return (
    <section className="card settings-card" aria-label="Apps never recorded">
      <div className="privacy-head">
        <h2>Apps never recorded</h2>
        <button type="button" className="control" onClick={onAdd}>
          Add app
        </button>
      </div>
      {apps.length === 0 && <p className="settings-note">None.</p>}
      <ul className="privacy-list">
        {apps.map((r) => (
          <li key={r.id}>
            <span className="privacy-pattern">{r.pattern}</span>
            <span className="settings-hint">{detail(r)}</span>
            <button
              type="button"
              className="control"
              aria-label={`Delete ${r.pattern}`}
              onClick={() => {
                onDelete(r);
              }}
            >
              Delete
            </button>
          </li>
        ))}
      </ul>
    </section>
  );
}
