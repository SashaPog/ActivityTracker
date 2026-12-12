// @ts-check
// knip as a list of findings: files, exports and packages that nothing uses.
// What counts as used is in app/knip.config.js.
import { repoPath, run, TOOLS } from "./repo.mjs";

/**
 * @typedef {import("./repo.mjs").Finding} Finding
 * @typedef {{name?: string, line?: number}} Item
 * @typedef {Record<string, string | Item[]> & {file: string}} Issue one file,
 *   with a list per kind: `exports`, `types`, `files`, `devDependencies`, …
 */

/**
 * `knip/exports`, `knip/types` and so on, one finding per name.
 * @param {Issue} issue its file is from `app/`
 * @returns {Finding[]}
 */
export function unusedIn(issue) {
  const file = repoPath(`app/${issue.file}`);
  return Object.entries(issue).flatMap(([kind, items]) => {
    if (typeof items === "string") return [];
    return items.map(({ name, line }) => ({
      ...{ rule: `knip/${kind}`, file, name: name ?? "(file)" },
      ...{ line: line ?? 1, value: 1 },
      message: `knip finds a problem of the kind "${kind}" (mostly: nothing uses it)`,
    }));
  });
}

/** @returns {Finding[]} */
export function unusedFindings() {
  const args = ["--directory", "app", "--reporter", "json", "--no-progress"];
  const r = run(process.execPath, [TOOLS.knip, ...args]);
  // 1: findings. Anything else is knip itself failing.
  if (r.status !== 0 && r.status !== 1) throw new Error(r.stderr || r.stdout);
  const report = /** @type {{issues: Issue[]}} */ (JSON.parse(r.stdout));
  return report.issues.flatMap(unusedIn);
}
