// The overlay panel widths live in two places: the window size in Rust
// (tracker-core overlay/place.rs) and the CSS tokens. They must match
// (task 4.7.1).
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, it } from "vitest";

const root = resolve(import.meta.dirname, "..", "..");
const read = (p: string) => readFileSync(resolve(root, p), "utf8");

it("overlay panel widths in tokens.css match the Rust window size", () => {
  const css = read("app/src/styles/tokens.css");
  const rs = read("tracker-core/src/overlay/place.rs");
  const px = (name: string) => new RegExp(`--${name}: (\\d+)px`).exec(css)?.[1];
  const rust = (name: string) =>
    new RegExp(`pub const ${name}: u32 = (\\d+);`).exec(rs)?.[1];
  expect(px("overlay-panel-max")).toBe(rust("WIDTH"));
  expect(px("overlay-panel-min")).toBe(rust("PANEL_MIN_WIDTH"));
  expect(px("overlay-panel-max")).toBeDefined();
});
