// @ts-check
// Clippy, ESLint and jscpd as lists of findings. Which rules run, and their
// limits, is in Cargo.toml, clippy.toml, app/eslint.config.js and JSCPD here.
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
  functionAt,
  GENERATED,
  output,
  repoPath,
  run,
  TOOLS,
} from "./repo.mjs";
import { rustShape } from "./rust-shape.mjs";
import { tsShape } from "./ts-shape.mjs";

/** @typedef {import("./repo.mjs").Finding} Finding */

/** A copy is at least this long. Any copy is a finding. */
export const JSCPD = { tokens: 50, lines: 5 };

/** Files that must be equal; `ext-tokens.test.ts` checks that (AUDIT U9). */
const COPIES = ["browser-extension/tokens.css"];

const NOT_COMPARED = [...COPIES, GENERATED];

/**
 * Fine in tests: a long one, one that stops at the first surprise, and one
 * with many asserts, which Clippy counts as branches.
 */
const NOT_IN_TESTS = new Set([
  "clippy::cognitive_complexity",
  "clippy::too_many_lines",
  "clippy::unwrap_used",
  "clippy::expect_used",
  "clippy::panic",
  "clippy::indexing_slicing",
]);

/**
 * How far a lint goes over its limit, from its message.
 * @param {string} message
 */
export function valueOf(message) {
  const patterns = [
    /\((\d+)(?:\/\d+)?\)/,
    /complexity of \(?(\d+)/,
    /Complexity from (\d+) to/,
    /literal (\d+) times/,
  ];
  for (const p of patterns) {
    const found = p.exec(message);
    if (found) return Number(found[1]);
  }
  return 1;
}

/**
 * @typedef {{file_name: string, line_start: number, column_start: number, is_primary: boolean}} Span
 * @typedef {{level: string, message: string, rendered: string, code: {code: string} | null, spans: Span[]}} Diagnostic
 */

/** @returns {Finding[]} */
export function clippyFindings() {
  const args = ["clippy", "--workspace", "--all-targets"];
  const r = run("cargo", [...args, "--message-format=json"]);
  const diagnostics = r.stdout
    .split("\n")
    .filter((line) => line.startsWith('{"reason":"compiler-message"'))
    .map((line) => /** @type {{message: Diagnostic}} */ (JSON.parse(line)))
    .map((m) => m.message);
  const errors = diagnostics.filter((d) => d.level === "error");
  if (r.status !== 0) {
    const text = errors.map((d) => d.rendered).join("\n");
    throw new Error(`cargo clippy failed:\n${text || r.stderr}`);
  }
  // A library is checked twice, the second time with its tests.
  /** @type {Map<string, Finding>} */
  const found = new Map();
  for (const d of diagnostics) {
    const span = d.spans.find((s) => s.is_primary);
    if (!span || !d.code) continue;
    const f = clippyFinding(d, d.code.code, span);
    if (!f) continue;
    const { line_start: line, column_start: column } = span;
    found.set(`${f.rule} ${f.file}:${String(line)}:${String(column)}`, f);
  }
  return [...found.values()];
}

/**
 * @param {Diagnostic} d
 * @param {string} rule
 * @param {Span} span
 * @returns {Finding | undefined} nothing if it is allowed there
 */
function clippyFinding(d, rule, span) {
  const file = repoPath(span.file_name);
  const line = span.line_start;
  const shape = rustShape().find((f) => f.file === file);
  const fn = functionAt(shape?.fns, line);
  const test = fn?.test ?? shape?.lines === 0;
  if (test && NOT_IN_TESTS.has(rule)) return undefined;
  const name = fn?.name ?? "(file)";
  return {
    rule,
    file,
    name,
    line,
    value: valueOf(d.message),
    message: d.message,
  };
}

/**
 * @param {string[]} paths from the repo root
 * @returns {Finding[]}
 */
export function eslintFindings(paths = ["app", "browser-extension"]) {
  const config = ["-c", "app/eslint.config.js", "-f", "json"];
  const r = run(process.execPath, [
    ...[TOOLS.eslint, ...config, "--no-warn-ignored", ...paths],
  ]);
  if (r.status === null || r.status > 1) throw new Error(r.stderr);
  /** @typedef {{ruleId: string | null, line: number, message: string}} Message */
  const results = /** @type {{filePath: string, messages: Message[]}[]} */ (
    JSON.parse(r.stdout)
  );
  return results
    .filter((f) => f.messages.length > 0)
    .flatMap(({ filePath, messages }) => {
      const file = repoPath(filePath);
      const { fns } = tsShape(file);
      return messages.map(({ ruleId, line, message }) => ({
        ...{ rule: ruleId ?? "eslint", file, line, message },
        name: functionAt(fns, line)?.name ?? "(file)",
        value: valueOf(message),
      }));
    });
}

/**
 * @typedef {{name: string, start: number, end: number}} Fragment
 * @typedef {{lines: number, firstFile: Fragment, secondFile: Fragment}} Clone
 */

/** @returns {Finding[]} */
export function copyFindings() {
  const dir = mkdtempSync(join(tmpdir(), "jscpd-"));
  try {
    const ignored = ["**/node_modules/**", "**/*.test.ts", "**/gen/**"];
    output(process.execPath, [
      TOOLS.jscpd,
      ...["-k", String(JSCPD.tokens), "-l", String(JSCPD.lines)],
      ...["-f", "rust,typescript,tsx,javascript,css"],
      ...["-i", [...ignored, ...NOT_COMPARED.map((c) => `**/${c}`)].join(",")],
      ...["-r", "json", "-o", dir, "."],
    ]);
    const report = /** @type {{duplicates: Clone[]}} */ (
      JSON.parse(readFileSync(join(dir, "jscpd-report.json"), "utf8"))
    );
    return report.duplicates.flatMap(copyFinding);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

/** @param {Clone} clone @returns {Finding[]} */
function copyFinding({ lines, firstFile, secondFile }) {
  const [a, b] = [firstFile, secondFile]
    .map(placeOf)
    .sort((x, y) => x.label.localeCompare(y.label));
  // A test may look like another test, or like the code it checks.
  if (!a || !b || a.test || b.test) return [];
  const message = `${String(lines)} lines are the same as ${b.file}:${String(b.line)}`;
  const name = `${a.name} = ${b.label}`;
  return [
    { rule: "jscpd", file: a.file, name, line: a.line, value: lines, message },
  ];
}

/** @param {Fragment} fragment */
function placeOf({ name: path, start, end }) {
  const file = repoPath(path);
  const fns = fnsOf(file);
  const middle = Math.floor((start + end) / 2);
  const fn = functionAt(fns, middle) ?? functionAt(fns, start);
  const name = fn?.name ?? "(file)";
  const label = `${file}#${name}`;
  return { file, line: start, name, label, test: fn?.test ?? false };
}

/** @param {string} file */
function fnsOf(file) {
  if (file.endsWith(".css")) return [];
  if (!file.endsWith(".rs")) return tsShape(file).fns;
  return rustShape().find((f) => f.file === file)?.fns;
}
