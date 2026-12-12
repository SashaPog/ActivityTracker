// @ts-check
// The lints for a few files: those changed since the last commit (part of
// `pnpm check:fast`) or the one Claude Code just edited (hooks/after-edit.mjs).
import { compare, readBaseline, toolOf } from "./baseline.mjs";
import { describe } from "./describe.mjs";
import { eslintFindings } from "./linters.mjs";
import { output, repoFiles } from "./repo.mjs";
import { sizeFindings } from "./size.mjs";
import { styleFindings } from "./styles.mjs";

const isScript = (/** @type {string} */ file) =>
  /^(app|browser-extension)\/.*\.(ts|tsx|js|mjs)$/.test(file);

/**
 * What breaks a rule in these files, as text. Better than the baseline is
 * fine here: `pnpm check:all` asks for the update.
 * @param {string[]} files
 * @param {{size: boolean}} options
 */
export function lintFiles(files, { size }) {
  const scripts = files.filter(isScript);
  const findings = [
    ...(scripts.length > 0 ? eslintFindings(scripts) : []),
    ...styleFindings(files),
    ...(size ? sizeFindings(files) : []),
  ];
  const entries = readBaseline().entries.filter(
    (e) =>
      files.includes(e.file) &&
      ["eslint", "size", "stylelint"].includes(toolOf(e.rule)),
  );
  return compare(entries, findings).broken.map(describe);
}

function changedFiles() {
  const diff = output("git", ["diff", "--name-only", "HEAD"]).split("\n");
  const created = output("git", ["ls-files", "-o", "--exclude-standard"]);
  const names = [...diff, ...created.split("\n")].filter(Boolean);
  return names.length > 0 ? repoFiles(...names) : [];
}

if (import.meta.main) {
  const broken = lintFiles(changedFiles(), { size: false });
  if (broken.length > 0) {
    console.error(broken.join("\n"));
    process.exit(1);
  }
}
