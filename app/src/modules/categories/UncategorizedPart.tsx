import { useState } from "react";
import type { CategoriesPage, CategoryEntry } from "../../api";
import type { Open } from "./CategoryDialogs";
import { CategorySelect } from "./CategoryFields";
import { ruleFor } from "./entries";
import { EntryRow } from "./EntryRow";
import { NEW_RULE } from "./rules";
import { useUncategorized } from "./useUncategorized";

const keyOf = (entry: CategoryEntry) => `${entry.kind} ${entry.value}`;

/** One rule for each picked entry, all with the category. */
function assignment(entries: CategoryEntry[], category: number): Open {
  const rules = entries.map((e) => ({ ...NEW_RULE, ...ruleFor(e), category }));
  const count = rules.length === 1 ? "1 rule" : `${String(rules.length)} rules`;
  return {
    box: "confirm",
    confirmed: {
      title: `Make ${count}?`,
      action: "Save",
      change: { kind: "save_rules", rules },
    },
  };
}

/** Assigns the checked entries to a category, each by a rule. */
function AssignBar(props: {
  page: CategoriesPage;
  checked: CategoryEntry[];
  show: (open: Open) => void;
}) {
  const { page, checked, show } = props;
  const [category, setCategory] = useState<number | null>(null);
  return (
    <div className="settings-inline cats-assign">
      <CategorySelect
        label="Category"
        value={category}
        categories={page.categories}
        none="Pick one"
        onChange={setCategory}
      />
      <button
        type="button"
        className="control primary"
        disabled={category === null || checked.length === 0}
        onClick={() => {
          if (category !== null) show(assignment(checked, category));
        }}
      >
        Assign selected
      </button>
    </div>
  );
}

const KINDS = [
  ["app", "Apps"],
  ["site", "Sites"],
] as const;

function Entries(props: {
  title: string;
  entries: CategoryEntry[];
  page: CategoriesPage;
  show: (open: Open) => void;
  picked: string[];
  onCheck: (key: string, on: boolean) => void;
}) {
  const { title, entries, page, show, picked, onCheck } = props;
  if (entries.length === 0) return null;
  return (
    <div className="cats-kind">
      <h3>
        {title} ({entries.length})
      </h3>
      <ul className="cats-list">
        {entries.map((entry) => (
          <EntryRow
            key={keyOf(entry)}
            entry={entry}
            page={page}
            onPick={(rule) => {
              show({ box: "rule", start: { ...NEW_RULE, ...rule } });
            }}
            lead={
              <input
                type="checkbox"
                aria-label={`Select ${entry.name}`}
                checked={picked.includes(keyOf(entry))}
                onChange={(e) => {
                  onCheck(keyOf(entry), e.target.checked);
                }}
              />
            }
          />
        ))}
      </ul>
    </div>
  );
}

export function UncategorizedPart(props: {
  page: CategoriesPage;
  show: (open: Open) => void;
}) {
  const { page, show } = props;
  const { value, error } = useUncategorized(page);
  const [picked, setPicked] = useState<string[]>([]);
  const [text, setText] = useState("");
  const entries = value ?? [];
  const checked = entries.filter((e) => picked.includes(keyOf(e)));
  const wanted = text.trim().toLowerCase();
  const found = entries.filter((e) => e.name.toLowerCase().includes(wanted));
  const check = (key: string, on: boolean) => {
    setPicked((now) => (on ? [...now, key] : now.filter((k) => k !== key)));
  };
  return (
    <section className="card settings-card" aria-label="Uncategorized">
      <div className="table-head">
        <h2>Uncategorized</h2>
        <span className="settings-hint">All days, the most time first.</span>
        <span className="grow" />
        <AssignBar page={page} checked={checked} show={show} />
      </div>
      <input
        type="search"
        className="control"
        aria-label="Search uncategorized"
        placeholder="Search an app or a site"
        value={text}
        onChange={(e) => {
          setText(e.target.value);
        }}
      />
      {value?.length === 0 && <p>Everything has a category.</p>}
      {KINDS.map(([kind, title]) => (
        <Entries
          key={kind}
          title={title}
          entries={found.filter((e) => e.kind === kind)}
          page={page}
          show={show}
          picked={picked}
          onCheck={check}
        />
      ))}
      {error && <p className="error">{error}</p>}
    </section>
  );
}
