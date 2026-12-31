import { expect, it } from "vitest";
import { drawn } from "./color";

it("draws a color no brighter than the theme allows, and none as grey", () => {
  expect(drawn("#facc15")).toBe(
    "oklch(from #facc15 min(l, var(--color-l-most)) c h)",
  );
  expect(drawn(null)).toBe("var(--track-strong)");
  expect(drawn("")).toBe("var(--track-strong)");
});
