import { useState } from "react";
import type { PrivacyRule } from "../../api";
import { holds } from "../../shell/lists";
import { Choice, SearchBox } from "../../shell/ListTools";
import { LEVEL_LABELS, LEVELS, TYPE_LABELS } from "./rules";

const MATCHES = [["", "any"], ...Object.entries(TYPE_LABELS)] as const;

/** The search and the choices above the rules, and the rules they leave. */
export function useRuleFilter(rules: PrivacyRule[]) {
  const [text, setText] = useState("");
  const [match, setMatch] = useState("");
  const [level, setLevel] = useState("");
  const found = rules.filter(
    (r) =>
      (match === "" || r.match_type === match) &&
      (level === "" || r.level === level) &&
      holds(text, r.pattern, r.alias),
  );
  const bar = (
    <div className="list-tools">
      <SearchBox
        label="Search the rules"
        placeholder="Search by pattern or name"
        value={text}
        onChange={setText}
      />
      <Choice
        label="Match"
        value={match}
        options={MATCHES}
        onChange={setMatch}
      />
      <Choice
        label="Level"
        value={level}
        options={[
          ["", "any"],
          ...LEVELS.map((l) => [l, LEVEL_LABELS[l]] as const),
        ]}
        onChange={setLevel}
      />
    </div>
  );
  return { found, bar };
}
