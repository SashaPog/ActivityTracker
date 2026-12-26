import type { Category } from "../../api";
import { categoryPath, family, placed } from "./tree";

/** A category as the form holds it. */
export interface CategoryDraft {
  name: string;
  color: string;
  productivity: number;
  parent: number | null;
}

/** A list to pick a number from, or nothing where `none` says so. */
function PickField(props: {
  label: string;
  value: number | null;
  options: [number, string][];
  none?: string;
  onChange: (value: number | null) => void;
}) {
  const { label, value, options, none, onChange } = props;
  return (
    <label className="settings-field">
      {label}
      <select
        className="control"
        value={value ?? ""}
        onChange={(e) => {
          onChange(e.target.value === "" ? null : Number(e.target.value));
        }}
      >
        {none !== undefined && <option value="">{none}</option>}
        {options.map(([id, name]) => (
          <option key={id} value={id}>
            {name}
          </option>
        ))}
      </select>
    </label>
  );
}

/** A pick of a category, or of the value `none` stands for. */
export function CategorySelect(props: {
  label: string;
  value: number | null;
  categories: Category[];
  none: string;
  /** Left out, with all under it. */
  except?: number;
  onChange: (id: number | null) => void;
}) {
  const { categories, except, ...rest } = props;
  const hidden = except === undefined ? [] : family(categories, except);
  const options = placed(categories)
    .filter((p) => !hidden.includes(p.category.id))
    .map(({ category: { id } }): [number, string] => [
      id,
      categoryPath(categories, id),
    ]);
  return <PickField {...rest} options={options} />;
}

export function LevelSelect(props: {
  label: string;
  value: number | null;
  levels: string[];
  /** The choice of no level, where there is one. */
  none?: string;
  onChange: (level: number | null) => void;
}) {
  const { levels, ...rest } = props;
  const options = levels.map((name, level): [number, string] => [level, name]);
  return <PickField {...rest} options={options} />;
}
