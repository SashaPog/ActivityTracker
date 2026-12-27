import type { CategoriesPage, CategoryRule } from "../../api";
import { IconButton } from "../../shell/IconButton";
import { icons } from "../../shell/icons";
import { Tag } from "../../shell/Tag";
import type { Open } from "./CategoryDialogs";
import { MATCH_LABELS, NEW_RULE, ruleCondition, toDraft } from "./rules";
import { categoryName } from "./tree";

type Show = (open: Open) => void;
type Props = { rule: CategoryRule; page: CategoriesPage; show: Show };

/** The rule this one loses against, and the way to win over it. */
function Conflict({ rule, page, show }: Props) {
  const lost = page.conflicts.find((c) => c.rule === rule.id);
  const winner = page.rules.find((r) => r.id === lost?.loses_to);
  if (winner === undefined) return null;
  const up: Open = {
    box: "confirm",
    confirmed: {
      title: "Move this rule up?",
      action: "Move up",
      change: { kind: "move_rule_up", id: rule.id, others: [winner.id] },
    },
  };
  return (
    <div className="settings-hint">
      Loses to {ruleCondition(winner)}{" "}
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
  );
}

/** The category and the level a rule gives. */
function Sets({ rule, page }: Omit<Props, "show">) {
  const category = page.categories.find((c) => c.id === rule.category);
  const level = rule.productivity;
  return (
    <span className="cats-sets">
      {rule.category !== null && (
        <Tag color={category?.color}>
          {categoryName(page.categories, rule.category)}
        </Tag>
      )}
      {level !== null && (
        <Tag color={`var(--level-${String(level)})`}>{page.levels[level]}</Tag>
      )}
    </span>
  );
}

function Buttons({ rule, show }: Omit<Props, "page">) {
  const condition = ruleCondition(rule);
  return (
    <>
      <IconButton
        label={`Edit ${condition}`}
        icon={icons.edit}
        onClick={() => {
          show({ box: "rule", start: toDraft(rule) });
        }}
      />
      <IconButton
        label={`Delete ${condition}`}
        icon={icons.trash}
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
      />
    </>
  );
}

function Row({ rule, page, show }: Props) {
  return (
    <tr>
      <td>
        {MATCH_LABELS[rule.match_type]}
        {!rule.enabled && <span className="settings-hint"> · off</span>}
      </td>
      <td>
        <span className="mono">{rule.pattern}</span>
        {rule.title_contains && (
          <span className="settings-hint">
            {" "}
            + title “{rule.title_contains}”
          </span>
        )}
        <Conflict rule={rule} page={page} show={show} />
      </td>
      <td>
        <Sets rule={rule} page={page} />
      </td>
      <td>{rule.rank > 0 ? rule.rank : "—"}</td>
      <td>
        <Buttons rule={rule} show={show} />
      </td>
    </tr>
  );
}

export function RulesList(props: { page: CategoriesPage; show: Show }) {
  const { page, show } = props;
  return (
    <section className="card settings-card" aria-label="Rules">
      <div className="table-head">
        <h2>Rules</h2>
        <span className="settings-hint">
          narrower wins: address › site › title › app › app kind
        </span>
        <span className="grow" />
        <button
          type="button"
          className="control primary"
          onClick={() => {
            show({ box: "rule", start: NEW_RULE });
          }}
        >
          {icons.plus}
          Add rule
        </button>
      </div>
      <table className="data-table">
        <thead>
          <tr>
            <th>When</th>
            <th>Pattern</th>
            <th>Sets</th>
            <th>Rank</th>
            <th />
          </tr>
        </thead>
        <tbody>
          {page.rules.map((rule) => (
            <Row key={rule.id} rule={rule} page={page} show={show} />
          ))}
        </tbody>
      </table>
    </section>
  );
}
