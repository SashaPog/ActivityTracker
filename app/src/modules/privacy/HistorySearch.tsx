import { useState } from "react";
import { privacySearch, type FoundInHistory } from "../../api";
import { useSave } from "../../settings/pageState";
import { TYPE_LABELS } from "./rules";

/** The search in the recorded history: a pick fills in the rule. */
export function HistorySearch({
  onPick,
}: {
  onPick: (found: FoundInHistory) => void;
}) {
  const [found, setFound] = useState<FoundInHistory[]>([]);
  const { error, save } = useSave();
  return (
    <div className="settings-field">
      <input
        type="search"
        className="control"
        placeholder="Find in your history"
        aria-label="Find in your history"
        onChange={(e) => {
          save(privacySearch(e.target.value), setFound);
        }}
      />
      {found.length > 0 && (
        <ul className="privacy-found">
          {found.map((f) => (
            <li key={`${f.match_type} ${f.pattern}`}>
              <button
                type="button"
                className="control"
                onClick={() => {
                  onPick(f);
                  setFound([]);
                }}
              >
                <span className="settings-hint">
                  {TYPE_LABELS[f.match_type]}
                </span>
                {f.pattern}
              </button>
            </li>
          ))}
        </ul>
      )}
      {error && <p className="error">{error}</p>}
    </div>
  );
}
