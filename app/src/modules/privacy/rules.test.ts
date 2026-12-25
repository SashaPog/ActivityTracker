import { describe, expect, it } from "vitest";
import { aliasHint, deleteEffect, neverRecorded } from "./rules";

const rule = {
  id: 1,
  match_type: "app" as const,
  pattern: "a.exe",
  level: "ignore" as const,
  alias: null,
  record_duration: false,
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
