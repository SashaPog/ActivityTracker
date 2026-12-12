// @ts-check
// Claude Code hook (.claude/settings.json), after every Edit or Write: formats
// the file, then runs the lints that need only seconds. Exit code 2 shows the
// findings to Claude. Clippy is left out: it needs the whole crate.
import { readFileSync, writeFileSync } from "node:fs";
import { extname, join } from "node:path";
import { text } from "node:stream/consumers";
import { lintFiles } from "../quality/changed.mjs";
import { repoFiles, repoPath, ROOT, run, TOOLS } from "../quality/repo.mjs";

const WEB = new Set([".ts", ".tsx", ".js", ".mjs", ".css", ".html", ".json"]);

/**
 * Formats the file in place. Through stdin, or rustfmt would also format
 * every module below it.
 * @param {string} file
 * @returns {string[]} why it could not
 */
function format(file) {
  const path = join(ROOT, file);
  const before = readFileSync(path, "utf8");
  const options = ["--end-of-line", "auto", "--stdin-filepath", file];
  const ignore = ["--ignore-path", "app/.prettierignore"];
  const r =
    extname(file) === ".rs"
      ? run("rustfmt", ["--edition", "2024"], { input: before })
      : run(process.execPath, [TOOLS.prettier, ...options, ...ignore], {
          input: before,
        });
  if (r.status !== 0) return [`${file} can't be formatted:\n${r.stderr}`];
  if (r.stdout !== before) writeFileSync(path, r.stdout);
  return [];
}

/** @param {string} file */
function check(file) {
  const type = extname(file);
  const ours = /^(app|browser-extension|\.claude)\//.test(file);
  if (type !== ".rs" && !(WEB.has(type) && ours)) return [];
  const problems = format(file);
  return problems.length > 0 ? problems : lintFiles([file], { size: true });
}

const input = /** @type {{tool_input?: {file_path?: string}}} */ (
  JSON.parse(await text(process.stdin))
);
const path = input.tool_input?.file_path;
const file = path === undefined ? "" : repoPath(path);
// Outside the repo, or ignored by Git: none of our business.
const known = file !== "" && !/^(\.\.|[a-z]:)/i.test(file);
const problems = known && repoFiles(file).length > 0 ? check(file) : [];
if (problems.length > 0) {
  console.error(`Code rules (docs/QUALITY.md):\n${problems.join("\n")}`);
  process.exit(2);
}
