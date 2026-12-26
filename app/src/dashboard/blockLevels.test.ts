import { describe, expect, it } from "vitest";
import { nextLevel, shownLevel, storedLevels } from "./blockLevels";

describe("block levels", () => {
  it("opens the details and goes back", () => {
    expect(nextLevel("compact")).toBe("detailed");
    expect(nextLevel("detailed")).toBeUndefined();
  });

  it("holds details back until they are let through", () => {
    expect(shownLevel("detailed", "compact", false)).toEqual({
      level: "compact",
      locked: true,
    });
    expect(shownLevel("detailed", "compact", true).locked).toBe(false);
    expect(shownLevel("detailed", "detailed", false).level).toBe("detailed");
  });

  it("keeps only levels of the stored map", () => {
    const stored = { games: "detailed", apps: "all" };
    expect(storedLevels(stored)).toEqual({ games: "detailed" });
  });
});
