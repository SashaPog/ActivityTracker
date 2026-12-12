// @ts-check
// Remembers which state of the code passed `pnpm check:all`, so that the Stop
// hook doesn't check the same code twice.
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { output, ROOT } from "./repo.mjs";

const PASSED = join(ROOT, "target", "check-all.passed");

/**
 * One hash of every file of the repo as it is on disk, new files included and
 * docs and IDE files left out: no check reads them. A commit doesn't change it. Git makes
 * it, with an index of its own; the real one isn't touched.
 */
export function treeHash() {
  const dir = mkdtempSync(join(tmpdir(), "tree-"));
  try {
    const env = { ...process.env, GIT_INDEX_FILE: join(dir, "index") };
    output(
      "git",
      ["add", "-A", "--", ".", ":!docs", ":!.idea", ":(exclude,glob)*.md"],
      { env },
    );
    return output("git", ["write-tree"], { env }).trim();
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

/** @param {string} hash */
export function rememberPassed(hash) {
  mkdirSync(dirname(PASSED), { recursive: true });
  writeFileSync(PASSED, hash);
}

/** @param {string} hash */
export const hasPassed = (hash) =>
  existsSync(PASSED) && readFileSync(PASSED, "utf8") === hash;
