// @ts-check
// `pnpm check:all`: every check of the repo. `pnpm check:fast`: those that
// take seconds, for the pre-commit hook. What each one covers, and what is
// left out: docs/QUALITY.md.
import { existsSync } from "node:fs";
import { join } from "node:path";
import { MODULES, ROOT, TOOLS } from "./quality/repo.mjs";
import { runChains } from "./quality/steps.mjs";
import { rememberPassed, treeHash } from "./quality/tree.mjs";

/** @typedef {import("./quality/steps.mjs").Step} Step */

/** @param {string} name @param {string[]} args @returns {Step} */
const node = (name, ...args) => ({ name, command: process.execPath, args });
/** @param {string} name @param {string[]} args @returns {Step} */
const cargo = (name, ...args) => ({ name, command: "cargo", args });

const QUALITY = "app/scripts/quality/check.mjs";
const fmt = cargo("cargo fmt", "fmt", "--all", "--check");
const prettier = node(
  "prettier",
  ...[TOOLS.prettier, "--check", "--end-of-line", "auto"],
  ...["--ignore-path", "app/.prettierignore"],
  ...["app", "browser-extension", ".claude"],
);
const sizes = node("sizes, copies and baseline", QUALITY, "size", "jscpd");

/** @param {string} config */
const tsc = (config) =>
  node(`typecheck ${config}`, TOOLS.tsc, "-p", `app/${config}`);

/** Cargo's steps share one lock, so they run one after the other. */
const all = [
  [
    fmt,
    sizes,
    node("clippy", QUALITY, "clippy"),
    cargo("cargo test", "test", "--workspace", "--quiet"),
  ],
  [node("eslint", QUALITY, "eslint"), node("stylelint", QUALITY, "stylelint")],
  [
    tsc("tsconfig.json"),
    tsc("tsconfig.node.json"),
    tsc("tsconfig.ext.json"),
    node("knip", QUALITY, "knip"),
  ],
  [
    prettier,
    node("vitest", TOOLS.vitest, "run", "--root", "app"),
    node("release check (source)", "app/scripts/check-release.mjs", "--source"),
  ],
];

const changed = node(
  "eslint and stylelint, changed files",
  "app/scripts/quality/changed.mjs",
);
const fast = [[fmt, sizes], [prettier], [changed]];

/** The app crate embeds `app/dist`, which a fresh clone doesn't have. */
async function buildUiOnce() {
  if (existsSync(join(ROOT, "app", "dist"))) return true;
  const vite = join(MODULES, "vite", "bin", "vite.js");
  return runChains([[node("vite build", vite, "build", "app")]]);
}

if (process.argv.includes("--fast")) {
  process.exit((await runChains(fast)) ? 0 : 1);
}
const hash = treeHash();
if (!(await buildUiOnce()) || !(await runChains(all))) process.exit(1);
// Not if someone edited a file meanwhile.
if (treeHash() === hash) rememberPassed(hash);
