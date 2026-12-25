/** A field for a PIN's digits, not shown. */
export function PinInput(props: {
  label: string;
  value: string;
  onChange: (value: string) => void;
  autoFocus?: boolean;
}) {
  const { label, value, onChange, autoFocus } = props;
  return (
    <input
      type="password"
      inputMode="numeric"
      maxLength={8}
      className="control"
      aria-label={label}
      autoFocus={autoFocus}
      value={value}
      onChange={(e) => {
        onChange(e.target.value);
      }}
    />
  );
}
