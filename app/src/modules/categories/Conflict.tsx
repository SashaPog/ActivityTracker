import type { CategoriesPage, CategoryRule } from "../../api";
import type { Open } from "./CategoryDialogs";
import { Tag } from "../../shell/Tag";
import { MATCH_LABELS } from "./rules";
import "./conflict.css";

/** What a rule looks for, the kind of condition apart from the words. */
function Condition({ rule }: { rule: CategoryRule }) {
  return (
    <span className="rule-condition">
      <Tag>{MATCH_LABELS[rule.match_type]}</Tag>
      <span className="rule-subject">
        {rule.pattern}
        {rule.title_contains && (
          <>
            {" "}
            <Tag>+ title</Tag> {rule.title_contains}
          </>
        )}
      </span>
    </span>
  );
}

/** One rule is named; more are counted, and listed on hover or focus. */
function Named({ rules }: { rules: CategoryRule[] }) {
  const [only] = rules;
  if (rules.length === 1) return <Condition rule={only} />;
  return (
    <span className="rule-more" tabIndex={0}>
      {rules.length} rules
      <ul className="rule-pop">
        {rules.map((r) => (
          <li key={r.id}>
            <Condition rule={r} />
          </li>
        ))}
      </ul>
    </span>
  );
}

/** Every rule this one beats, and every one it loses against. */
export function Conflict(props: {
  rule: CategoryRule;
  page: CategoriesPage;
  show: (open: Open) => void;
}) {
  const { rule, page, show } = props;
  const named = (ids: number[]) => page.rules.filter((r) => ids.includes(r.id));
  const beats = named(
    page.conflicts.filter((c) => c.loses_to === rule.id).map((c) => c.rule),
  );
  const winners = named(
    page.conflicts.filter((c) => c.rule === rule.id).map((c) => c.loses_to),
  );
  const up: Open = {
    box: "confirm",
    confirmed: {
      title: "Move this rule up?",
      action: "Move up",
      change: {
        kind: "move_rule_up",
        id: rule.id,
        others: winners.map((w) => w.id),
      },
    },
  };
  return (
    <>
      {beats.length > 0 && (
        <div className="settings-hint">
          <span className="rule-wins">Wins</span> over <Named rules={beats} />
        </div>
      )}
      {winners.length > 0 && (
        <div className="settings-hint">
          <span className="rule-loses">Loses</span> to <Named rules={winners} />{" "}
          <button
            type="button"
            className="card-link"
            onClick={() => {
              show(up);
            }}
          >
            Move this rule up
          </button>
        </div>
      )}
    </>
  );
}
