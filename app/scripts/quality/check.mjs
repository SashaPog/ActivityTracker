// @ts-check
// `pnpm quality [clippy] [eslint] [jscpd] [knip] [size] [stylelint]`: the code
// rules of docs/QUALITY.md. Without names it runs all of them. Anything not listed in
// quality/baseline.json fails.
//
// `pnpm quality:update` takes what is fixed off the list. It can't add to it.
import {
  committedBaselines,
  compare,
  growth,
  invalid,
  readBaseline,
  shrink,
  toolOf,
  writeBaseline,
} from "./baseline.mjs";
import { describe, describeOld } from "./describe.mjs";
import { clippyFindings, copyFindings, eslintFindings } from "./linters.mjs";
import { sizeFindings } from "./size.mjs";
import { styleFindings } from "./styles.mjs";
import { unusedFindings } from "./unused.mjs";

/** @typedef {import("./baseline.mjs").Tool} Tool */

/** @type {Record<Tool, () => import("./repo.mjs").Finding[]>} */
const TOOLS = {
  size: () => sizeFindings(),
  jscpd: copyFindings,
  stylelint: () => styleFindings(),
  knip: unusedFindings,
  eslint: () => eslintFindings(),
  clippy: clippyFindings,
};

/** @param {string} title @param {string[]} lines */
function report(title, lines) {
  if (lines.length === 0) return false;
  console.error(`${title}\n- ${lines.join("\n- ")}\n`);
  return true;
}

/** @param {Tool[]} tools */
function check(tools) {
  const baseline = readBaseline();
  const findings = tools.flatMap((t) => TOOLS[t]());
  const entries = baseline.entries.filter((e) =>
    tools.includes(toolOf(e.rule)),
  );
  const { broken, outdated } = compare(entries, findings);
  const grown = new Set(
    committedBaselines().flatMap((b) => growth(b, baseline)),
  );
  const failed = [
    report("Breaks a rule of docs/QUALITY.md:", broken.map(describe)),
    report(
      "Better than the list says. Run `pnpm quality:update`:",
      outdated.map(describeOld),
    ),
    report("quality/baseline.json may only shrink:", [...grown]),
    report("quality/baseline.json is wrong:", invalid(baseline)),
  ];
  if (failed.includes(true)) process.exit(1);
  console.log(
    `${tools.join(", ")}: OK, ${String(entries.length)} old violations left`,
  );
}

function update() {
  const { rules, entries } = readBaseline();
  const findings = Object.values(TOOLS).flatMap((find) => find());
  const kept = shrink(entries, findings);
  writeBaseline({ rules, entries: kept });
  console.log(`${String(entries.length)} → ${String(kept.length)} entries`);
}

if (import.meta.main) {
  const args = process.argv.slice(2);
  const all = /** @type {Tool[]} */ (Object.keys(TOOLS));
  const unknown = args.filter((a) => a !== "--update" && !(a in TOOLS));
  if (unknown.length > 0) {
    console.error(`Unknown: ${unknown.join(", ")}. Known: ${all.join(", ")}`);
    process.exit(1);
  }
  if (args.includes("--update")) update();
  else check(args.length > 0 ? /** @type {Tool[]} */ (args) : all);
}
