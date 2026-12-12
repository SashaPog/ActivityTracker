// @ts-check
// The repo and its tools, for the quality check.
import { spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { join, relative, resolve } from "node:path";

export const ROOT = resolve(import.meta.dirname, "..", "..", "..");
export const MODULES = join(ROOT, "app", "node_modules");

/** Written by `pnpm types:update`; the code rules don't apply. */
export const GENERATED = "app/src/api/generated.ts";

/** Node tools, started without pnpm: it adds half a second to each. */
export const TOOLS = {
  eslint: join(MODULES, "eslint", "bin", "eslint.js"),
  jscpd: join(MODULES, "jscpd", "run-jscpd.js"),
  knip: join(MODULES, "knip", "bin", "knip.js"),
  prettier: join(MODULES, "prettier", "bin", "prettier.cjs"),
  stylelint: join(MODULES, "stylelint", "bin", "stylelint.mjs"),
  tsc: join(MODULES, "typescript", "bin", "tsc"),
  vitest: join(MODULES, "vitest", "vitest.mjs"),
};

/**
 * @typedef {object} Finding One broken rule at one place.
 * @property {string} rule `clippy::…`, an ESLint rule, `jscpd` or `size/…`
 * @property {string} file from the repo root, with `/`
 * @property {string} name the function, type or file it is about
 * @property {number} value how far it goes: lines, complexity, count; 1 if
 *   the rule has no number
 * @property {number} line
 * @property {string} message
 *
 * @typedef {{name: string, start: number, end: number, test: boolean}} FnShape
 */

/**
 * Runs a program from the repo root, without a shell.
 * @param {string} command
 * @param {string[]} args
 * @param {{input?: string, env?: NodeJS.ProcessEnv}} [options]
 */
export function run(command, args, options = {}) {
  const r = spawnSync(command, args, {
    cwd: ROOT,
    encoding: "utf8",
    maxBuffer: 1 << 28,
    ...options,
  });
  if (r.error) throw r.error;
  return { status: r.status, stdout: r.stdout, stderr: r.stderr };
}

/**
 * The same, but a failure is an error.
 * @param {string} command
 * @param {string[]} args
 * @param {{input?: string, env?: NodeJS.ProcessEnv}} [options]
 */
export function output(command, args, options) {
  const r = run(command, args, options);
  if (r.status !== 0) {
    throw new Error(`${command} ${args[0] ?? ""} failed:\n${r.stderr}`);
  }
  return r.stdout;
}

/** @param {string} path absolute, or from the repo root */
export const repoPath = (path) =>
  relative(ROOT, resolve(ROOT, path)).replaceAll("\\", "/");

/**
 * The files of the repo, new ones included, ignored and deleted ones not.
 * @param {string[]} patterns
 */
export function repoFiles(...patterns) {
  const args = ["ls-files", "-co", "--exclude-standard", "--", ...patterns];
  const files = output("git", args).split("\n").filter(Boolean);
  return [...new Set(files)].filter((f) => existsSync(join(ROOT, f)));
}

/**
 * The innermost function around a line.
 * @param {FnShape[] | undefined} fns
 * @param {number} line
 */
export function functionAt(fns, line) {
  return (fns ?? [])
    .filter((f) => f.start <= line && line <= f.end)
    .reduce(
      (best, f) =>
        !best || f.end - f.start <= best.end - best.start ? f : best,
      /** @type {FnShape | undefined} */ (undefined),
    );
}
