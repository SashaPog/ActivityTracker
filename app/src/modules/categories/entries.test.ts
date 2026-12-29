import { describe, expect, it } from "vitest";
import type { CategoryEntry } from "../../api";
import { ruleFor } from "./entries";

const entry = (kind: CategoryEntry["kind"], value: string): CategoryEntry => ({
  kind,
  category: null,
  name: value,
  value,
  ms: 1,
  game: false,
  rules: [],
  level_ms: [0, 0, 0, 0, 0],
  pages: [],
});

describe("ruleFor", () => {
  it("makes a domain rule for a site and an app rule for an app", () => {
    expect(ruleFor(entry("site", "example.com"))).toEqual({
      match_type: "domain",
      pattern: "example.com",
    });
    expect(ruleFor(entry("app", "code.exe")).match_type).toBe("app");
  });
});
