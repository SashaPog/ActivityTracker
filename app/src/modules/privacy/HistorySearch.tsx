import { privacySearch, type FoundInHistory } from "../../api";
import { HistoryBox } from "../../settings/HistoryBox";
import { TYPE_LABELS } from "./rules";

/** The search in the recorded history: a pick fills in the rule. */
export function HistorySearch({
  onPick,
}: {
  onPick: (found: FoundInHistory) => void;
}) {
  return (
    <HistoryBox search={privacySearch}>
      {(found, clear) =>
        found.length > 0 && (
          <ul className="privacy-found">
            {found.map((f) => (
              <li key={`${f.match_type} ${f.pattern}`}>
                <button
                  type="button"
                  className="control"
                  onClick={() => {
                    onPick(f);
                    clear();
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
        )
      }
    </HistoryBox>
  );
}
