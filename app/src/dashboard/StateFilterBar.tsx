import { STATE_LABELS } from "../format";
import type { StateOnly } from "./stateFilter";

const CHOICES: (StateOnly | null)[] = [null, "active", "passive", "afk"];

/** Which time the blocks of Detailed show (task 7.5). */
export function StateFilterBar(props: {
  /** Only Detailed has it. */
  detailed: boolean;
  only: StateOnly | null;
  onChange: (only: StateOnly | null) => void;
}) {
  if (!props.detailed) return null;
  return (
    <div className="state-filter">
      <span className="label">Blocks show</span>
      <div className="segmented" role="group" aria-label="State filter">
        {CHOICES.map((c) => (
          <button
            key={c ?? "all"}
            type="button"
            aria-pressed={c === props.only}
            onClick={() => {
              props.onChange(c);
            }}
          >
            {c && <span className={`swatch ${c}`} />}
            {c ? STATE_LABELS[c] : "All time"}
          </button>
        ))}
      </div>
      <span className="state-hint">
        Choose a state to see what its time was spent on.
      </span>
    </div>
  );
}
