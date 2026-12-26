import { describe, expect, it } from "vitest";
import type { CategoriesPage, CategoryRule } from "../../api";
import {
  isComplete,
  NEW_RULE,
  ruleAction,
  ruleCondition,
  ruleSentence,
} from "./rules";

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

describe("a rule in words", () => {
  const page = {
    categories: [
      { id: 1, parent: null, name: "Work", color: "", productivity: 1 },
    ],
    levels: ["Focus", "Useful"],
  } as Parameters<typeof ruleSentence>[0];

  it("says what counts as what", () => {
    const draft = { ...NEW_RULE, pattern: "example.com", category: 1 };
    expect(ruleSentence(page, draft)).toBe(
      "All time of the site example.com counts as Work.",
    );
    expect(
      ruleSentence(page, {
        ...draft,
        category: null,
        productivity: 1,
        title_contains: "docs",
      }),
    ).toBe(
      "All time of the site example.com with “docs” in the title is rated Useful.",
    );
    expect(ruleSentence(page, NEW_RULE)).toBeNull();
  });
});
