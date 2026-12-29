import type { PrivacyRule } from "../../api";
import { IconButton } from "../../shell/IconButton";
import { icons } from "../../shell/icons";
import { limited } from "../../shell/lists";
import { MoreList } from "../../shell/MoreList";
import { Tag } from "../../shell/Tag";
import { letterTile } from "../../site/badge";
import { SiteTile } from "../../site/SiteTile";
import { LEVEL_LABELS, neverRecorded, TYPE_LABELS, type Keeps } from "./rules";
import { useRuleFilter } from "./RuleFilters";
import { FIRST, ShortList } from "../../shell/ShortList";

export interface RuleActions {
  onEdit: (rule: PrivacyRule) => void;
  onDelete: (rule: PrivacyRule) => void;
}

/** What is kept of the time of an ignored thing. */
function kept(rule: PrivacyRule): string {
  const { keep_name } = rule as PrivacyRule & Keeps;
  if (rule.level === "alias" && keep_name !== undefined)
    return keep_name ? "real name too" : "alias only";
  if (rule.level !== "ignore") return "—";
  return rule.record_duration ? "as Private time" : "nothing";
}

function RuleRow({
  rule,
  onEdit,
  onDelete,
}: RuleActions & { rule: PrivacyRule }) {
  return (
    <tr>
      <td>{TYPE_LABELS[rule.match_type]}</td>
      <td className="mono">{rule.pattern}</td>
      <td>
        <Tag tone={rule.level}>{LEVEL_LABELS[rule.level]}</Tag>
      </td>
      <td>{rule.alias ?? "—"}</td>
      <td>{kept(rule)}</td>
      <td>
        <IconButton
          label={`Edit ${rule.pattern}`}
          icon={icons.edit}
          onClick={() => {
            onEdit(rule);
          }}
        />
        <IconButton
          label={`Delete ${rule.pattern}`}
          icon={icons.trash}
          onClick={() => {
            onDelete(rule);
          }}
        />
      </td>
    </tr>
  );
}

function Table({
  rules,
  onEdit,
  onDelete,
}: RuleActions & { rules: PrivacyRule[] }) {
  return (
    <table className="data-table">
      <thead>
        <tr>
          <th>Match</th>
          <th>Pattern</th>
          <th>Level</th>
          <th>Shown as</th>
          <th>Time kept</th>
          <th />
        </tr>
      </thead>
      <tbody>
        {rules.map((r) => (
          <RuleRow key={r.id} rule={r} onEdit={onEdit} onDelete={onDelete} />
        ))}
      </tbody>
    </table>
  );
}

/** All the rules, in their window: by text, match and level. */
function Browser({
  rules,
  ...actions
}: RuleActions & { rules: PrivacyRule[] }) {
  const { found, bar } = useRuleFilter(rules);
  return (
    <>
      {bar}
      <Table rules={found} {...actions} />
    </>
  );
}

function Head({ onAdd }: { onAdd: () => void }) {
  return (
    <div className="table-head">
      <h2>Rules</h2>
      <span className="settings-hint">
        most specific wins: address › site › title › app; then Ignore › Alias ›
        Hidden
      </span>
      <span className="grow" />
      <button type="button" className="control primary" onClick={onAdd}>
        {icons.plus}
        Add rule
      </button>
    </div>
  );
}

/** The rules, without those of the apps never recorded. */
export function RulesCard(
  props: RuleActions & { rules: PrivacyRule[]; onAdd: () => void },
) {
  const { rules, onAdd, onEdit, onDelete } = props;
  const all = rules.filter((r) => !neverRecorded(r));
  const { found, bar } = useRuleFilter(all);
  return (
    <section className="card settings-card" aria-label="Rules">
      <Head onAdd={onAdd} />
      {all.length === 0 && <p className="settings-note">No rules yet.</p>}
      {all.length > 0 && (
        <>
          {bar}
          <Table
            rules={limited(found, FIRST)}
            onEdit={onEdit}
            onDelete={onDelete}
          />
        </>
      )}
      {all.length > 0 && found.length === 0 && (
        <p className="settings-note">Nothing matches.</p>
      )}
      {found.length > FIRST && (
        <MoreList
          label={`All ${String(found.length)} rules`}
          title="Privacy rules"
        >
          <Browser rules={all} onEdit={onEdit} onDelete={onDelete} />
        </MoreList>
      )}
    </section>
  );
}

function NeverList({
  apps,
  onDelete,
}: {
  apps: PrivacyRule[];
  onDelete: (rule: PrivacyRule) => void;
}) {
  return (
    <ul className="privacy-list">
      {apps.map((r) => (
        <li key={r.id}>
          <SiteTile tile={letterTile(r.pattern)} />
          <span className="privacy-pattern mono">{r.pattern}</span>
          <span className="settings-hint">
            {r.record_duration ? "kept as Private time" : "no trace"}
          </span>
          <IconButton
            label={`Delete ${r.pattern}`}
            icon={icons.trash}
            onClick={() => {
              onDelete(r);
            }}
          />
        </li>
      ))}
    </ul>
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
      <div className="table-head">
        <h2>Apps never recorded</h2>
        <span className="grow" />
        <button type="button" className="control" onClick={onAdd}>
          {icons.plus}
          Add app
        </button>
      </div>
      {apps.length === 0 && <p className="settings-note">None.</p>}
      <ShortList
        items={apps}
        words={(r) => [r.pattern]}
        title="Apps never recorded"
      >
        {(found) => <NeverList apps={found} onDelete={onDelete} />}
      </ShortList>
    </section>
  );
}
