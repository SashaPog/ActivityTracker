// @ts-check
// stylelint as a list of findings: sizes of text and corners that don't come
// from a token. What is allowed is in app/stylelint.config.js.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { repoFiles, repoPath, ROOT, run, TOOLS } from "./repo.mjs";

/** @typedef {import("./repo.mjs").Finding} Finding */

/** Where the tokens are defined, and its copy. */
const isTokens = (/** @type {string} */ file) => file.endsWith("/tokens.css");

/**
 * The selector of the rule around a line: its last line, if it has several.
 * @param {string[]} lines
 * @param {number} line
 */
export function selectorAt(lines, line) {
  const head = lines.slice(0, line).findLast((l) => l.trimEnd().endsWith("{"));
  return head?.replace("{", "").trim() ?? "(file)";
}

/**
 * The rule is named after the property: `stylelint/font-size`.
 * @param {string} text
 */
export function styleRule(text) {
  const property = /for property "([\w-]+)"/.exec(text)?.[1] ?? "other";
  return `stylelint/${property.endsWith("-radius") ? "border-radius" : property}`;
}

/** @param {string[]} [only] check only these files */
export function styleFindings(only) {
  const files = repoFiles("*.css")
    .filter((f) => /^(app\/src|browser-extension)\//.test(f) && !isTokens(f))
    .filter((f) => !only || only.includes(f));
  if (files.length === 0) return [];
  const config = ["--config", "app/stylelint.config.js", "-f", "json"];
  const r = run(process.execPath, [TOOLS.stylelint, ...config, ...files]);
  // 2: findings. The report goes to stderr then.
  if (r.status !== 0 && r.status !== 2) throw new Error(r.stderr);
  /** @typedef {{source: string, warnings: {line: number, text: string}[]}} Result */
  const results = /** @type {Result[]} */ (JSON.parse(r.stdout || r.stderr));
  return results.flatMap(fileFindings);
}

/**
 * @param {{source: string, warnings: {line: number, text: string}[]}} result
 * @returns {Finding[]}
 */
function fileFindings({ source, warnings }) {
  const file = repoPath(source);
  const lines = readFileSync(join(ROOT, file), "utf8").split("\n");
  return warnings.map(({ line, text }) => ({
    ...{ rule: styleRule(text), file, line, value: 1 },
    name: selectorAt(lines, line),
    message: `${text.replace(/ \([\w-]+\)$/, "")}: use a token of tokens.css`,
  }));
}
