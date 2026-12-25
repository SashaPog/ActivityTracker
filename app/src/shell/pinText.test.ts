import { describe, expect, it } from "vitest";
import { newPinProblem, refusal } from "./pinText";

const status = {
  has_pin: true,
  unlocked: false,
  locked_until_ms: null,
  detailed_requires_pin: false,
};

describe("PIN texts", () => {
  it("tells a wrong PIN from a wait", () => {
    expect(refusal(status)).toBe("Wrong PIN.");
    expect(refusal({ ...status, locked_until_ms: 1 })).toMatch(/Try again/);
  });

  it("checks a new PIN", () => {
    expect(newPinProblem("123", "123")).not.toBeNull();
    expect(newPinProblem("12a4", "12a4")).not.toBeNull();
    expect(newPinProblem("1234", "1235")).not.toBeNull();
    expect(newPinProblem("1234", "1234")).toBeNull();
  });
});
