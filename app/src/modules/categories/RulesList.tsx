import type { CategoriesPage, CategoryRule } from "../../api";
import type { Open } from "./CategoryDialogs";
import { NEW_RULE, ruleAction, ruleCondition, toDraft } from "./rules";

/** The rule this one loses against, and the way to win over it. */
function Conflict(props: {
  rule: CategoryRule;
  page: CategoriesPage;
  show: (open: Open) => void;
}) {
  const { rule, page, show } = props;
  const lost = page.conflicts.find((c) => c.rule === rule.id);
  const winner = page.rules.find((r) => r.id === lost?.loses_to);
  if (winner === undefined) return null;
  return (
    <div className="settings-hint">
      Loses to {ruleCondition(winner)}{" "}
      <button
        type="button"
        className="control"
        onClick={() => {
          show({
            box: "confirm",
            confirmed: {
              title: "Move this rule up?",
              action: "Move up",
              change: {
                kind: "move_rule_up",
                id: rule.id,
                others: [winner.id],
              },
            },
          });
        }}
      >
        Move this rule up
      </button>
    </div>
  );
}

function Row(props: {
  rule: CategoryRule;
  page: CategoriesPage;
  show: (open: Open) => void;
}) {
  const { rule, page, show } = props;
  const condition = ruleCondition(rule);
  return (
    <li className="cats-row">
      <div className="cats-name">
        {condition}
        {!rule.enabled && <span className="settings-hint"> · off</span>}
        <Conflict rule={rule} page={page} show={show} />
      </div>
      <span>{ruleAction(page, rule)}</span>
      <span className="settings-hint">
        {rule.rank > 0 ? `rank ${String(rule.rank)}` : ""}
      </span>
      <button
        type="button"
        className="control"
        aria-label={`Edit ${condition}`}
        onClick={() => {
          show({ box: "rule", start: toDraft(rule) });
        }}
      >
        Edit
      </button>
      <button
        type="button"
        className="control"
        aria-label={`Delete ${condition}`}
        onClick={() => {
          show({
            box: "confirm",
            confirmed: {
              title: "Delete this rule?",
              action: "Delete",
              change: { kind: "delete_rule", id: rule.id },
            },
          });
        }}
      >
        Delete
      </button>
    </li>
  );
}

export function RulesList({
  page,
  show,
}: {
  page: CategoriesPage;
  show: (open: Open) => void;
}) {
  return (
    <section className="card settings-card" aria-label="Rules">
      <div className="cats-head">
        <h2>Rules</h2>
        <button
          type="button"
          className="control"
          onClick={() => {
            show({ box: "rule", start: NEW_RULE });
          }}
        >
          Add rule
        </button>
      </div>
      <p className="settings-note">
        The narrower one wins: address, site, title, app, app kind.
      </p>
      <ul className="cats-list">
        {page.rules.map((rule) => (
          <Row key={rule.id} rule={rule} page={page} show={show} />
        ))}
      </ul>
    </section>
  );
}
