import { useState } from "react";
import type { CategoriesPage, CategoryEntry } from "../../api";
import { SHORTEST } from "../../dashboard/sessions";
import { holds, limited, LIMITS } from "../../shell/lists";
import { Choice, Limit, SearchBox } from "../../shell/ListTools";
import type { Open } from "./CategoryDialogs";
import { CategorySelect } from "./CategoryFields";
import { ruleFor } from "./entries";
import { EntryRow } from "./EntryRow";
import { KINDS, kindOf } from "./overview";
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

type Narrowed = {
  kind: string;
  text: string;
  /** Entries under this many minutes are left out. */
  minutes: string;
  limit: number;
};

const EVERY: Narrowed = {
  kind: "",
  text: "",
  minutes: "0",
  limit: LIMITS[0],
};

/** The kinds that can lack a category. */
const LISTED = KINDS.filter(([k]) => k !== "alias");

function Filters(props: {
  value: Narrowed;
  onChange: (value: Narrowed) => void;
}) {
  const { value, onChange } = props;
  return (
    <div className="list-filters">
      <SearchBox
        label="Search uncategorized"
        placeholder="Search an app or a site"
        value={value.text}
        onChange={(text) => {
          onChange({ ...value, text });
        }}
      />
      <Choice
        label="Kind"
        value={value.kind}
        options={[["", "any"], ...LISTED.map(([k, m]) => [k, m] as const)]}
        onChange={(kind) => {
          onChange({ ...value, kind });
        }}
      />
      <Choice
        label="Hide shorter than"
        value={value.minutes}
        options={SHORTEST.map((m) => [
          String(m),
          m === 0 ? "nothing" : `${String(m)} min`,
        ])}
        onChange={(minutes) => {
          onChange({ ...value, minutes });
        }}
      />
      <Limit
        value={value.limit}
        onChange={(limit) => {
          onChange({ ...value, limit });
        }}
      />
    </div>
  );
}

function Entries(props: {
  title: string;
  entries: CategoryEntry[];
  limit: number;
  page: CategoriesPage;
  show: (open: Open) => void;
  picked: string[];
  onCheck: (key: string, on: boolean) => void;
}) {
  const { title, entries, limit, page, show, picked, onCheck } = props;
  if (entries.length === 0) return null;
  const shown = limited(entries, limit);
  const of = shown.length < entries.length ? `${String(shown.length)} of ` : "";
  return (
    <div className="cats-kind">
      <h3>
        {title} ({of}
        {entries.length})
      </h3>
      <ul className="cats-list">
        {shown.map((entry) => (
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
  const [narrowed, setNarrowed] = useState(EVERY);
  const entries = value ?? [];
  const checked = entries.filter((e) => picked.includes(keyOf(e)));
  const least = Number(narrowed.minutes) * 60_000;
  const found = entries.filter(
    (e) => e.ms >= least && holds(narrowed.text, e.name, e.value),
  );
  const check = (key: string, on: boolean) => {
    setPicked((now) => (on ? [...now, key] : now.filter((k) => k !== key)));
  };
  return (
    <section className="card settings-card" aria-label="Uncategorized">
      <div className="table-head">
        <h2>Uncategorized</h2>
        <span className="settings-hint">
          All days, the most time first.
          {checked.length > 0 && ` ${String(checked.length)} selected.`}
        </span>
        <span className="grow" />
        <AssignBar page={page} checked={checked} show={show} />
      </div>
      <Filters value={narrowed} onChange={setNarrowed} />
      {value?.length === 0 && <p>Everything has a category.</p>}
      {LISTED.filter(([k]) => ["", k].includes(narrowed.kind)).map(
        ([kind, title]) => (
          <Entries
            key={kind}
            title={title}
            entries={found.filter((e) => kindOf(e) === kind)}
            limit={narrowed.limit}
            page={page}
            show={show}
            picked={picked}
            onCheck={check}
          />
        ),
      )}
      {error && <p className="error">{error}</p>}
    </section>
  );
}
