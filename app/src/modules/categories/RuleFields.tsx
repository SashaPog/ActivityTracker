import type {
  CategoriesPage,
  CategoryMatch,
  CategoryRuleDraft,
} from "../../api";
import { CategorySelect, LevelSelect } from "./CategoryFields";
import { MATCH_LABELS, PATTERN_HINTS } from "./rules";

interface Fields {
  rule: CategoryRuleDraft;
  onChange: (changes: Partial<CategoryRuleDraft>) => void;
}

/** What the rule looks at. */
export function ConditionFields({ rule, onChange }: Fields) {
  return (
    <>
      <label className="settings-field">
        When
        <select
          className="control"
          value={rule.match_type}
          onChange={(e) => {
            onChange({ match_type: e.target.value as CategoryMatch });
          }}
        >
          {Object.entries(MATCH_LABELS)
            // Genres come with task 7.10.
            .filter(([type]) => type !== "genre")
            .map(([type, label]) => (
              <option key={type} value={type}>
                {label}
              </option>
            ))}
        </select>
      </label>
      <label className="settings-field">
        Pattern
        <input
          className="control"
          value={rule.pattern}
          placeholder={PATTERN_HINTS[rule.match_type]}
          required
          onChange={(e) => {
            onChange({ pattern: e.target.value });
          }}
        />
      </label>
      {rule.match_type !== "title" && (
        <label className="settings-field">
          Only if the title contains (optional)
          <input
            className="control"
            value={rule.title_contains ?? ""}
            onChange={(e) => {
              onChange({ title_contains: e.target.value || null });
            }}
          />
        </label>
      )}
    </>
  );
}

/** What it gives. */
export function ActionFields(props: Fields & { page: CategoriesPage }) {
  const { rule, onChange, page } = props;
  return (
    <>
      <CategorySelect
        label="Category"
        value={rule.category}
        categories={page.categories}
        none="Leave it"
        onChange={(category) => {
          onChange({ category });
        }}
      />
      <LevelSelect
        label="Productivity"
        value={rule.productivity}
        levels={page.levels}
        none="The category's own"
        onChange={(productivity) => {
          onChange({ productivity });
        }}
      />
    </>
  );
}
