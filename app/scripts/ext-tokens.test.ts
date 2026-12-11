// The extension popup uses a copy of the design tokens (it cannot load
// files outside its folder); they must not drift apart (task 4.7).
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { expect, it } from "vitest";

const root = resolve(import.meta.dirname, "..", "..");
const read = (p: string) =>
  readFileSync(resolve(root, p), "utf8").replace(/\r\n/g, "\n");

it("browser-extension/tokens.css is a copy of app/src/styles/tokens.css", () => {
  expect(read("browser-extension/tokens.css")).toBe(
    read("app/src/styles/tokens.css"),
  );
});
