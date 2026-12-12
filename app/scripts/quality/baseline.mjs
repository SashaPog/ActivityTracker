// @ts-check
// The list of old violations, `quality/baseline.json`: what is on it is
// allowed, and the list may only get shorter (docs/QUALITY.md).
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { output, ROOT } from "./repo.mjs";

const BASELINE = "quality/baseline.json";

/**
 * @typedef {import("./repo.mjs").Finding} Finding
 * @typedef {"clippy" | "eslint" | "jscpd" | "knip" | "size" | "stylelint"} Tool
 *
 * @typedef {object} Entry
 * @property {string} rule
 * @property {string} file
 * @property {string} name
 * @property {number} value the sum, if the rule is broken there several times
 * @property {string} audit the finding in docs/AUDIT.md
 *
 * @typedef {{rules: string[], entries: Entry[]}} Baseline `rules`: those that
 *   may have entries. Any other rule has to be followed everywhere.
 * @typedef {Finding & {was?: number}} Grouped
 */

/** @param {string} rule @returns {Tool} */
export function toolOf(rule) {
  if (rule.startsWith("clippy::")) return "clippy";
  if (/^(size|rust)\//.test(rule)) return "size";
  if (rule.startsWith("stylelint/")) return "stylelint";
  if (rule.startsWith("knip/")) return "knip";
  return rule === "jscpd" ? "jscpd" : "eslint";
}

/** @param {{rule: string, file: string, name: string}} x */
const keyOf = (x) => [x.rule, x.file, x.name].join(" | ");

/**
 * One finding per rule, file and name, the values added up.
 * @param {Finding[]} findings
 */
function group(findings) {
  /** @type {Map<string, Grouped>} */
  const groups = new Map();
  for (const f of findings) {
    const seen = groups.get(keyOf(f));
    groups.set(keyOf(f), { ...f, value: f.value + (seen?.value ?? 0) });
  }
  return groups;
}

/**
 * @param {Entry[]} entries those of the tools that ran
 * @param {Finding[]} findings
 */
export function compare(entries, findings) {
  const now = group(findings);
  const allowed = new Map(entries.map((e) => [keyOf(e), e.value]));
  /** @type {Grouped[]} */
  const broken = [];
  for (const [key, f] of now) {
    const was = allowed.get(key);
    if (was === undefined) broken.push(f);
    else if (f.value > was) broken.push({ ...f, was });
  }
  const outdated = entries.filter(
    (e) => (now.get(keyOf(e))?.value ?? 0) < e.value,
  );
  return { broken, outdated };
}

/** The name without its type, module or outer function. @param {string} name */
const ownName = (name) => name.split(/::|\//).at(-1);

/**
 * The list without what is fixed, with lower numbers where it got better, and
 * with the new place of a function that only moved. Never anything new.
 * @param {Entry[]} entries
 * @param {Finding[]} findings
 */
export function shrink(entries, findings) {
  const now = group(findings);
  const kept = entries.filter((e) => now.has(keyOf(e)));
  const known = new Set(kept.map(keyOf));
  const fresh = [...now.values()].filter((f) => !known.has(keyOf(f)));
  const moved = entries
    .filter((e) => !known.has(keyOf(e)))
    .flatMap((e) => {
      const at = fresh.findIndex(
        (f) =>
          f.rule === e.rule &&
          ownName(f.name) === ownName(e.name) &&
          f.value <= e.value,
      );
      const [f] = at < 0 ? [] : fresh.splice(at, 1);
      return f ? [{ ...e, file: f.file, name: f.name, value: f.value }] : [];
    });
  const lowered = kept.map((e) => ({
    ...e,
    value: Math.min(e.value, now.get(keyOf(e))?.value ?? e.value),
  }));
  return [...lowered, ...moved];
}

/**
 * How the list grew against an older one. A rule the older one doesn't have is
 * new, and may bring its entries.
 * @param {Baseline} older
 * @param {Baseline} now
 */
export function growth(older, now) {
  const size = (/** @type {Baseline} */ b, /** @type {string} */ rule) => {
    const own = b.entries.filter((e) => e.rule === rule);
    return { count: own.length, sum: own.reduce((s, e) => s + e.value, 0) };
  };
  return older.rules.flatMap((rule) => {
    const was = size(older, rule);
    const is = size(now, rule);
    if (is.count <= was.count && is.sum <= was.sum) return [];
    const show = (/** @type {typeof is} */ s) =>
      `${String(s.count)} entries, sum ${String(s.sum)}`;
    return [`${rule}: ${show(is)}; it was ${show(was)}`];
  });
}

/** What is wrong with the list itself. @param {Baseline} b */
export function invalid(b) {
  return b.entries
    .filter((e) => !b.rules.includes(e.rule) || !e.audit)
    .map((e) => `${keyOf(e)}: needs a rule from "rules" and an AUDIT.md ID`);
}

/** @returns {Baseline} */
export const readBaseline = () =>
  JSON.parse(readFileSync(join(ROOT, BASELINE), "utf8"));

/** One line per entry, so that a diff shows what left. @param {Baseline} b */
export function writeBaseline({ rules, entries }) {
  const list = (/** @type {unknown[]} */ items) =>
    items.map((i) => `    ${JSON.stringify(i)}`).join(",\n");
  const sorted = entries.toSorted((a, b) => keyOf(a).localeCompare(keyOf(b)));
  const text = `{\n  "rules": [\n${list(rules.toSorted())}\n  ],\n  "entries": [\n${list(sorted)}\n  ]\n}\n`;
  writeFileSync(join(ROOT, BASELINE), text);
}

/** Every committed version, the newest first. @returns {Baseline[]} */
export function committedBaselines() {
  const commits = output("git", ["log", "--format=%H", "--", BASELINE]);
  return commits
    .split("\n")
    .filter(Boolean)
    .map((c) => JSON.parse(output("git", ["show", `${c}:${BASELINE}`])));
}
