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
    <div className="settings-inline">
      <CategorySelect
        label="Category"
        value={category}
        categories={page.categories}
        none="Pick one"
        onChange={setCategory}
      />
      <button
        type="button"
        className="control"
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

export function UncategorizedPart(props: {
  page: CategoriesPage;
  show: (open: Open) => void;
}) {
  const { page, show } = props;
  const { value, error } = useUncategorized(page);
  const [picked, setPicked] = useState<string[]>([]);
  const entries = value ?? [];
  const checked = entries.filter((e) => picked.includes(keyOf(e)));
  return (
    <section className="card settings-card" aria-label="Uncategorized">
      <h2>Uncategorized</h2>
      <p className="settings-note">All days, the most time first.</p>
      <AssignBar page={page} checked={checked} show={show} />
      {value?.length === 0 && <p>Everything has a category.</p>}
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
                  const key = keyOf(entry);
                  setPicked((now) =>
                    e.target.checked
                      ? [...now, key]
                      : now.filter((k) => k !== key),
                  );
                }}
              />
            }
          />
        ))}
      </ul>
      {error && <p className="error">{error}</p>}
    </section>
  );
}
