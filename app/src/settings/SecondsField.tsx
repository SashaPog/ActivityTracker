import { useState } from "react";
import { MAX_AFK_S, MIN_AFK_S, parseAfkSeconds } from "./appRules";

/**
 * A threshold in seconds. Saved on Enter or when the field loses the focus,
 * not per key: "30" passes through "3". With a `placeholder` (the inherited
 * value) an empty field saves `null`; without one it goes back to `value`.
 */
export function SecondsField(props: {
  label: string;
  value: number | null;
  placeholder?: number;
  onSave: (seconds: number | null) => void;
}) {
  const { label, value, placeholder, onSave } = props;
  /** What is being typed; `null` while the stored value shows. */
  const [draft, setDraft] = useState<string | null>(null);

  const commit = () => {
    if (draft === null) return;
    setDraft(null);
    const seconds = parseAfkSeconds(draft);
    if (seconds === null && placeholder === undefined) return;
    if (seconds !== value) onSave(seconds);
  };

  return (
    <input
      type="number"
      className="control seconds"
      aria-label={label}
      min={MIN_AFK_S}
      max={MAX_AFK_S}
      placeholder={placeholder?.toString()}
      value={draft ?? value?.toString() ?? ""}
      onChange={(e) => {
        setDraft(e.target.value);
      }}
      onBlur={commit}
      onKeyDown={(e) => {
        if (e.key === "Enter") commit();
        if (e.key === "Escape") setDraft(null);
      }}
    />
  );
}
