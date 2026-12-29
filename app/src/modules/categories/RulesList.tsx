import { useState } from "react";
import type { CategoriesPage, CategoryRule } from "../../api";
import { LIMITS, limited } from "../../shell/lists";
import { Choice, Limit, SearchBox } from "../../shell/ListTools";
import { IconButton } from "../../shell/IconButton";
import { icons } from "../../shell/icons";
import { Tag } from "../../shell/Tag";
import type { Open } from "./CategoryDialogs";
import {
  filterRules,
  MATCH_LABELS,
  NEW_RULE,
  ruleCondition,
  toDraft,
  type RuleFilter,
} from "./rules";
import { categoryName, placed } from "./tree";

type Show = (open: Open) => void;
type Props = { rule: CategoryRule; page: CategoriesPage; show: Show };

/** The conditions of the rules with these ids, as one line. */
const conditions = (rules: CategoryRule[]) =>
  rules.map(ruleCondition).join(", ");

/** Every rule this one beats, and every one it loses against. */
function Conflict({ rule, page, show }: Props) {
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
          <span className="rule-wins">Wins</span> over {conditions(beats)}
        </div>
      )}
      {winners.length > 0 && (
        <div className="settings-hint">
          <span className="rule-loses">Loses</span> to {conditions(winners)}{" "}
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
      <td>
        <Buttons rule={rule} show={show} />
      </td>
    </tr>
  );
}

const EVERY: RuleFilter = { text: "", when: "", category: "" };

/** What to look for among the rules, and how many to show. */
function Filters(props: {
  page: CategoriesPage;
  filter: RuleFilter;
  onFilter: (filter: RuleFilter) => void;
  limit: number;
  onLimit: (limit: number) => void;
}) {
  const { page, filter, onFilter, limit, onLimit } = props;
  const used = new Set(page.rules.map((r) => r.match_type));
  return (
    <div className="list-filters">
      <SearchBox
        label="Search rules"
        placeholder="Search by pattern"
        value={filter.text}
        onChange={(text) => {
          onFilter({ ...filter, text });
        }}
      />
      <Choice
        label="When"
        value={filter.when}
        options={[
          ["", "any"],
          ...Object.entries(MATCH_LABELS).filter(([type]) =>
            used.has(type as CategoryRule["match_type"]),
          ),
        ]}
        onChange={(when) => {
          onFilter({ ...filter, when });
        }}
      />
      <Choice
        label="Sets"
        value={filter.category}
        options={[
          ["", "any"],
          ...placed(page.categories).map(
            ({ category: c, depth }) =>
              [String(c.id), "– ".repeat(depth) + c.name] as const,
          ),
        ]}
        onChange={(category) => {
          onFilter({ ...filter, category });
        }}
      />
      <Limit value={limit} onChange={onLimit} />
    </div>
  );
}

function Table(props: {
  rules: CategoryRule[];
  page: CategoriesPage;
  show: Show;
}) {
  const { rules, page, show } = props;
  return (
    <table className="data-table">
      <thead>
        <tr>
          <th>When</th>
          <th>Pattern</th>
          <th>Sets</th>
          <th />
        </tr>
      </thead>
      <tbody>
        {rules.map((rule) => (
          <Row key={rule.id} rule={rule} page={page} show={show} />
        ))}
      </tbody>
    </table>
  );
}

export function RulesList(props: { page: CategoriesPage; show: Show }) {
  const { page, show } = props;
  const [filter, setFilter] = useState(EVERY);
  const [limit, setLimit] = useState<number>(LIMITS[0]);
  const found = filterRules(page, filter);
  const shown = limited(found, limit);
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
      <Filters
        page={page}
        filter={filter}
        onFilter={setFilter}
        limit={limit}
        onLimit={setLimit}
      />
      <Table rules={shown} page={page} show={show} />
      <p className="settings-note">
        {shown.length} of {page.rules.length} rules shown.
      </p>
    </section>
  );
}
