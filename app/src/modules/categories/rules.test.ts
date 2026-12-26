import { describe, expect, it } from "vitest";
import type { CategoriesPage, CategoryRule } from "../../api";
import { isComplete, NEW_RULE, ruleAction, ruleCondition } from "./rules";

const page = {
  categories: [
    { id: 7, parent: null, name: "Video", color: "", productivity: 4 },
  ],
  levels: ["Focus work", "Other work", "Neutral", "Personal", "Distracting"],
} as CategoriesPage;

const rule: CategoryRule = {
  id: 1,
  rank: 0,
  match_type: "domain",
  pattern: "youtube.com",
  title_contains: "lecture",
  category: 7,
  productivity: 0,
  enabled: true,
};

describe("category rules", () => {
  it("says what a rule looks at and what it gives", () => {
    expect(ruleCondition(rule)).toBe("Site youtube.com + title “lecture”");
    expect(ruleAction(page, rule)).toBe("Video · Focus work");
    expect(ruleAction(page, { ...rule, productivity: null })).toBe("Video");
  });

  it("needs a pattern and something to give", () => {
    expect(isComplete(NEW_RULE)).toBe(false);
    expect(isComplete({ ...NEW_RULE, pattern: "example.com" })).toBe(false);
    expect(
      isComplete({ ...NEW_RULE, pattern: "example.com", category: 7 }),
    ).toBe(true);
  });
});
