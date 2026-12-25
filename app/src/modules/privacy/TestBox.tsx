import { useState } from "react";
import { privacyTest, type PrivacyRule } from "../../api";
import { useSave } from "../../settings/pageState";
import { LEVEL_LABELS, TYPE_LABELS } from "./rules";

const named = (r: PrivacyRule) =>
  `${LEVEL_LABELS[r.level]}: ${TYPE_LABELS[r.match_type]} ${r.pattern}`;

function Result({ rules }: { rules: PrivacyRule[] }) {
  if (rules.length === 0)
    return <p className="settings-note">No rule matches: recorded as usual.</p>;
  const [winner, ...rest] = rules;
  return (
    <>
      <p className="settings-label">
        Wins — {named(winner)}
        {winner.alias !== null && ` → “${winner.alias}”`}
      </p>
      {rest.length > 0 && (
        <p className="settings-note">
          Also matches: {rest.map(named).join(", ")}
        </p>
      )}
    </>
  );
}

/** What the rules make of a typed address, title or app. */
export function TestBox() {
  const [rules, setRules] = useState<PrivacyRule[] | null>(null);
  const { error, save } = useSave();
  return (
    <div className="settings-field">
      <input
        type="search"
        className="control"
        placeholder="Test: an address, a window title or an app"
        aria-label="Test the rules"
        onChange={(e) => {
          const text = e.target.value.trim();
          if (text === "") setRules(null);
          else save(privacyTest(text), setRules);
        }}
      />
      {rules !== null && <Result rules={rules} />}
      {error && <p className="error">{error}</p>}
    </div>
  );
}
