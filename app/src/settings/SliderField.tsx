import { useState } from "react";
import { SettingRow } from "./SettingRow";

/**
 * A slider that saves at every step, so what it controls (the overlay)
 * follows the drag. The number shows what is being dragged until the stored
 * value has caught up, so it never flashes the old value in between.
 */
export function SliderField(props: {
  label: string;
  hint?: string;
  value: number;
  /** The least and the most. */
  limits: readonly [number, number];
  step: number;
  /** The value as shown beside the slider, e.g. "80 %". */
  format: (value: number) => string;
  onCommit: (value: number) => void;
  onReset?: () => void;
}) {
  const { label, hint, value, limits, step, format, onCommit } = props;
  /** What was last set by hand; `null` once the stored value shows it. */
  const [draft, setDraft] = useState<number | null>(null);

  // The stored value caught up: it shows again (set while rendering, as React allows).
  if (draft !== null && draft === value) setDraft(null);

  const shown = draft ?? value;

  return (
    <SettingRow label={label} hint={hint} onReset={props.onReset}>
      <input
        type="range"
        aria-label={label}
        min={limits[0]}
        max={limits[1]}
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
      <span className="settings-unit">{format(shown)}</span>
    </SettingRow>
  );
}
