import { describe, expect, it } from "vitest";
import { clampPassiveCap } from "./passiveCap";

describe("clampPassiveCap", () => {
  it("keeps whole hours from 1 to 24", () => {
    expect(clampPassiveCap(1)).toBe(1);
    expect(clampPassiveCap(2.9)).toBe(2);
    expect(clampPassiveCap(24)).toBe(24);
    expect(clampPassiveCap(99)).toBe(24);
  });

  it("ignores an empty or invalid field", () => {
    for (const v of [0, -1, NaN]) expect(clampPassiveCap(v)).toBeNull();
  });
});
