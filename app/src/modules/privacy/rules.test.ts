import { describe, expect, it } from "vitest";
import { TELLING } from "../../../../browser-extension/popupModel.js";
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

  it("warns of the same names as the extension's popup", () => {
    for (const name of ["secret", "Porn", "casino night", "Reading", "Docs"]) {
      expect(TELLING.test(name), name).toBe(aliasHint(name) !== null);
    }
  });

  it("knows the apps never recorded, and what a deletion does", () => {
    expect(neverRecorded(rule)).toBe(true);
    expect(neverRecorded({ ...rule, level: "hidden" })).toBe(false);
    expect(deleteEffect({ ...rule, level: "hidden" })).toMatch(/real names/);
    expect(deleteEffect(rule)).toMatch(/as usual/);
  });
});
