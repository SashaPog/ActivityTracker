// @ts-check
// Files, exports and packages that nothing uses (AUDIT C14). An export that
// only a test uses is fine. Old findings are in quality/baseline.json.

/** @type {import("knip").KnipConfig} */
export default {
  // Started by path: by Claude Code (.claude/settings.json) and check-all.mjs.
  entry: [
    "scripts/hooks/*.mjs",
    "scripts/quality/changed.mjs",
    "design/*.tsx",
    "design/vite.config.ts",
  ],
  // Run by path (TOOLS in scripts/quality/repo.mjs).
  ignoreDependencies: ["jscpd"],
  // Generated: the types inside other types are exported too.
  ignoreIssues: { "src/api/generated.ts": ["types"] },
};
