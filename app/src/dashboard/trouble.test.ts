import { describe, expect, it } from "vitest";
import { troubleText } from "./trouble";

describe("troubleText (task F.1.5)", () => {
  it("only tells when the app can do nothing about it", () => {
    const t = troubleText({ type: "write_failed" });
    expect(t.title).toBe("Nothing is being saved");
    expect(t.canRecordAgain).toBe(false);
  });

  it("names until when a clock behind waits, and offers a way out", () => {
    const t = troubleText(
      { type: "clock_behind", until_ms: 5 },
      (ms) => `t${String(ms)}`,
    );
    expect(t.text).toContain("waits until t5.");
    expect(t.canRecordAgain).toBe(true);
  });
});
