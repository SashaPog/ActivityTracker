import { useState } from "react";
import type { PrivacyRule } from "../../api";
import { IconButton } from "../../shell/IconButton";
import { icons } from "../../shell/icons";
import { holds, limited } from "../../shell/lists";
import { Choice, SearchBox } from "../../shell/ListTools";
import { MoreList } from "../../shell/MoreList";
import { Tag } from "../../shell/Tag";
import { letterTile } from "../../site/badge";
import { SiteTile } from "../../site/SiteTile";
import { LEVEL_LABELS, LEVELS, neverRecorded, TYPE_LABELS } from "./rules";
import { FIRST, ShortList } from "./ShortList";
import { TestBox } from "./TestBox";

export interface RuleActions {
  onEdit: (rule: PrivacyRule) => void;
  onDelete: (rule: PrivacyRule) => void;
}

/** What is kept of the time of an ignored thing. */
function kept(rule: PrivacyRule): string {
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

/** All the rules, in their window: by text and by level. */
function Browser({
  rules,
  ...actions
}: RuleActions & { rules: PrivacyRule[] }) {
  const [text, setText] = useState("");
  const [level, setLevel] = useState("");
  const found = rules.filter(
    (r) =>
      (level === "" || r.level === level) && holds(text, r.pattern, r.alias),
  );
  return (
    <>
      <div className="list-tools">
        <SearchBox
          label="Search the rules"
          placeholder="Search by pattern or name"
          value={text}
          onChange={setText}
        />
        <Choice
          label="Level"
          value={level}
          options={[
            ["", "any"],
            ...LEVELS.map((l) => [l, LEVEL_LABELS[l]] as const),
          ]}
          onChange={setLevel}
        />
      </div>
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
  const shown = rules.filter((r) => !neverRecorded(r));
  return (
    <section className="card settings-card" aria-label="Rules">
      <Head onAdd={onAdd} />
      <TestBox />
      {shown.length === 0 && <p className="settings-note">No rules yet.</p>}
      {shown.length > 0 && (
        <Table
          rules={limited(shown, FIRST)}
          onEdit={onEdit}
          onDelete={onDelete}
        />
      )}
      {shown.length > FIRST && (
        <MoreList
          label={`All ${String(shown.length)} rules: search and filter`}
          title="Privacy rules"
        >
          <Browser rules={shown} onEdit={onEdit} onDelete={onDelete} />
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
