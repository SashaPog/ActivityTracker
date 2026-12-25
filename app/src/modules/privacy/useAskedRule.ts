import { useEffect } from "react";
import type { PrivacyPage, RuleRequest } from "../../api";
import { useWaitingRule } from "../../shell/useRuleRequest";
import type { Open } from "./PrivacyDialogs";
import { NEW_RULE, toInput } from "./rules";

/**
 * The box for a request: a new rule for the site, or the one it is under,
 * after the PIN if that one is hidden. `null` until the rules are there.
 */
function boxFor(request: RuleRequest, page: PrivacyPage): Open | null {
  const { rule_id: id, pattern } = request;
  if (id === null) {
    return {
      box: "rule",
      editing: { id: null, rule: { ...NEW_RULE, pattern } },
    };
  }
  if (page.locked) return { box: "unlock" };
  const rule = page.rules.find((r) => r.id === id);
  return rule ? { box: "rule", editing: { id, rule: toInput(rule) } } : null;
}

/**
 * Opens what "Hide this site" asked for, once the screen knows the rules.
 * `reload` and `show` must be the same function on each render. Returns how
 * to give the request up.
 */
export function useAskedRule(
  page: PrivacyPage | null,
  reload: () => void,
  show: (open: Open) => void,
): () => void {
  const { request, done } = useWaitingRule();
  // The rules may be older than the request.
  useEffect(() => {
    if (request !== null) reload();
  }, [request, reload]);
  useEffect(() => {
    if (request === null || page === null) return;
    const open = boxFor(request, page);
    if (open === null) return;
    show(open);
    // Behind the PIN: kept until the rules show.
    if (open.box !== "unlock") done();
  }, [request, page, show, done]);
  return done;
}
