import { useState } from "react";

/**
 * A slider that saves when it is let go (pointer up, a key up, leaving the
 * field), not at every step of the drag: each step would write the
 * settings and move the overlay (task R.17.3).
 */
export function SliderField(props: {
  label: string;
  hint?: string;
  value: number;
  min: number;
  max: number;
  step: number;
  /** The text after the label for the value shown, e.g. "80%". */
  format: (value: number) => string;
  onCommit: (value: number) => void;
}) {
  const { label, hint, value, min, max, step, format, onCommit } = props;
  /** What is being dragged; `null` while the stored value shows. */
  const [draft, setDraft] = useState<number | null>(null);

  const commit = () => {
    if (draft === null) return;
    setDraft(null);
    if (draft !== value) onCommit(draft);
  };
  const shown = draft ?? value;

  return (
    <label className="settings-field">
      <span className="settings-label">
        {label} {format(shown)}
      </span>
      <input
        type="range"
        min={min}
        max={max}
        step={step}
        value={shown}
        onChange={(e) => {
          setDraft(Number(e.target.value));
        }}
        onPointerUp={commit}
        onKeyUp={commit}
        onBlur={commit}
      />
      {hint !== undefined && <span className="settings-hint">{hint}</span>}
    </label>
  );
}
