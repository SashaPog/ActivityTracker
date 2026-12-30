import { LIMITS } from "./lists";

export function SearchBox(props: {
  label: string;
  placeholder: string;
  value: string;
  onChange: (value: string) => void;
}) {
  const { label, placeholder, value, onChange } = props;
  return (
    <input
      type="search"
      className="control list-search"
      aria-label={label}
      placeholder={placeholder}
      value={value}
      onChange={(e) => {
        onChange(e.target.value);
      }}
    />
  );
}

export function Choice(props: {
  label: string;
  value: string;
  options: readonly (readonly [string, string])[];
  onChange: (value: string) => void;
}) {
  const { label, value, options, onChange } = props;
  return (
    <label className="label choice">
      {label}
      <select
        className="control"
        value={value}
        onChange={(e) => {
          onChange(e.target.value);
        }}
      >
        {options.map(([key, text]) => (
          <option key={key} value={key}>
            {text}
          </option>
        ))}
      </select>
    </label>
  );
}

/** How many rows to show. */
export function Limit(props: {
  value: number;
  onChange: (value: number) => void;
}) {
  return (
    <Choice
      label="Show"
      value={String(props.value)}
      options={LIMITS.map((n) => [String(n), n === 0 ? "all" : String(n)])}
      onChange={(v) => {
        props.onChange(Number(v));
      }}
    />
  );
}
