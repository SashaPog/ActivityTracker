import { useState } from "react";

/**
 * A slider that saves at every step, so what it controls (the overlay)
 * follows the drag. The number shows what is being dragged until the stored
 * value has caught up, so it never flashes the old value in between.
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
  /** What was last set by hand; `null` once the stored value shows it. */
  const [draft, setDraft] = useState<number | null>(null);

  // The stored value caught up: it shows again (set while rendering, as React allows).
  if (draft !== null && draft === value) setDraft(null);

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
          const next = Number(e.target.value);
          setDraft(next);
          onCommit(next);
        }}
        // A save that failed leaves the stored value: show it again.
        onBlur={() => {
          setDraft(null);
        }}
      />
      {hint !== undefined && <span className="settings-hint">{hint}</span>}
    </label>
  );
}
