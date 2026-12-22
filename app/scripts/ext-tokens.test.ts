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

it("the dev extension's badge uses the tokens' accent (task 4.9.2)", () => {
  const accent = /--accent:\s*(#[0-9a-f]{6});/i.exec(
    read("app/src/styles/tokens.css"),
  )?.[1];
  // popupModel.js is read as text: this config does not type-check plain JS.
  const badge = /DEV_BADGE = \{ text: "DEV", color: "(#[0-9a-f]{6})" \}/i.exec(
    read("browser-extension/popupModel.js"),
  )?.[1];
  expect(accent).toBeDefined();
  expect(badge).toBe(accent);
});
