import { describe, expect, it } from "vitest";
import {
  aliasHint,
  canRestore,
  deleteEffect,
  neverRecorded,
  toInput,
} from "./rules";

const rule = {
  id: 1,
  match_type: "app" as const,
  pattern: "a.exe",
  level: "ignore" as const,
  alias: null,
  record_duration: false,
  keep_name: null,
};

describe("privacy rules", () => {
  it("warns of an alias that tells", () => {
    expect(aliasHint("My secret site")).not.toBeNull();
    expect(aliasHint("Reading")).toBeNull();
  });

  it("knows the apps never recorded, and what a deletion does", () => {
    expect(neverRecorded(rule)).toBe(true);
    expect(neverRecorded({ ...rule, level: "hidden" })).toBe(false);
    expect(deleteEffect({ ...rule, level: "hidden" })).toMatch(/real names/);
    expect(deleteEffect(rule)).toMatch(/as usual/);
  });
});

describe("an alias rule's real names", () => {
  const alias = {
    ...rule,
    match_type: "domain" as const,
    level: "alias" as const,
  };

  it("says whether deleting brings them back", () => {
    expect(deleteEffect({ ...alias, keep_name: true })).toMatch(/shows them/);
    expect(deleteEffect({ ...alias, keep_name: false })).toMatch(/cannot/);
    expect(
      deleteEffect({ ...alias, level: "ignore", keep_name: true }),
    ).toMatch(/shows them/);
  });

  it("offers giving back to a site only for a rule made before", () => {
    expect(canRestore(alias)).toBe(true);
    expect(canRestore({ ...alias, keep_name: false })).toBe(false);
    expect(canRestore({ ...alias, keep_name: true })).toBe(false);
  });

  it("an edit sends what was chosen when the rule was added", () => {
    expect(toInput({ ...alias, keep_name: true }).keep_name).toBe(true);
    expect(toInput(alias).keep_name).toBeNull();
  });
});
