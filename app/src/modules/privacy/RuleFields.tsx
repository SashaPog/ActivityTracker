import { useEffect, useState } from "react";
import {
  privacyCovers,
  type Level,
  type MatchType,
  type RuleInput,
} from "../../api";
import { formatDuration } from "../../format";
import { SwitchRow } from "../../settings/SwitchRow";
import {
  aliasHint,
  LEVEL_HINTS,
  LEVEL_LABELS,
  LEVELS,
  MATCH_TYPES,
  TYPE_HINTS,
  TYPE_LABELS,
} from "./rules";

interface Fields {
  rule: RuleInput;
  onChange: (changes: Partial<RuleInput>) => void;
}

/** How much recorded time the typed pattern covers. */
function Covers({ rule }: { rule: RuleInput }) {
  const [ms, setMs] = useState(0);
  const { match_type: type, pattern } = rule;
  useEffect(() => {
    let cancelled = false;
    privacyCovers(type, pattern).then(
      (n) => {
        if (!cancelled) setMs(n);
      },
      () => {
        if (!cancelled) setMs(0);
      },
    );
    return () => {
      cancelled = true;
    };
  }, [type, pattern]);
  if (ms === 0) return null;
  return (
    <p className="settings-note">
      Covers {formatDuration(ms)} recorded so far.
    </p>
  );
}

/** What the rule is about. */
export function TargetFields({ rule, onChange }: Fields) {
  return (
    <>
      <label className="settings-field">
        <span className="settings-label">Match</span>
        <select
          className="control"
          value={rule.match_type}
          onChange={(e) => {
            onChange({ match_type: e.target.value as MatchType });
          }}
        >
          {MATCH_TYPES.map((t) => (
            <option key={t} value={t}>
              {TYPE_LABELS[t]}
            </option>
          ))}
        </select>
      </label>
      <label className="settings-field">
        <span className="settings-label">Pattern</span>
        <input
          className="control"
          required
          placeholder={TYPE_HINTS[rule.match_type]}
          value={rule.pattern}
          onChange={(e) => {
            onChange({ pattern: e.target.value });
          }}
        />
      </label>
      <Covers rule={rule} />
    </>
  );
}

function AliasField({
  rule,
  onChange,
  names,
}: Fields & { names: readonly string[] }) {
  const hint = aliasHint(rule.alias ?? "");
  return (
    <label className="settings-field">
      <span className="settings-label">
        Shown as{rule.level === "hidden" && " (optional)"}
      </span>
      <input
        className="control"
        list="privacy-aliases"
        required={rule.level === "alias"}
        maxLength={100}
        placeholder="Reading, Project B"
        value={rule.alias ?? ""}
        onChange={(e) => {
          onChange({ alias: e.target.value });
        }}
      />
      <datalist id="privacy-aliases">
        {names.map((n) => (
          <option key={n} value={n} />
        ))}
      </datalist>
      {hint !== null && <span className="settings-warning">{hint}</span>}
    </label>
  );
}

/** What happens to it. */
export function LevelFields({
  rule,
  onChange,
  names,
}: Fields & { names: readonly string[] }) {
  return (
    <>
      <label className="settings-field">
        <span className="settings-label">Level</span>
        <select
          className="control"
          value={rule.level}
          onChange={(e) => {
            onChange({ level: e.target.value as Level });
          }}
        >
          {LEVELS.map((l) => (
            <option key={l} value={l}>
              {LEVEL_LABELS[l]}
            </option>
          ))}
        </select>
        <span className="settings-hint">{LEVEL_HINTS[rule.level]}</span>
      </label>
      {rule.level !== "ignore" && (
        <AliasField rule={rule} onChange={onChange} names={names} />
      )}
      {rule.level === "ignore" && (
        <SwitchRow
          label="Keep the time, as Private time"
          hint="Off: the time is a gap, as if the PC was not used."
          checked={rule.record_duration}
          onChange={(on) => {
            onChange({ record_duration: on });
          }}
        />
      )}
    </>
  );
}
