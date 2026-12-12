// @ts-check
// Claude Code hook (.claude/settings.json), when Claude is about to end its
// turn: the code has to pass `pnpm check:all`. Code that already passed is not
// checked again, so a turn without code changes costs a fraction of a second.
import { text } from "node:stream/consumers";
import { run } from "../quality/repo.mjs";
import { hasPassed, treeHash } from "../quality/tree.mjs";

const input = /** @type {{stop_hook_active?: boolean}} */ (
  JSON.parse(await text(process.stdin))
);
if (!hasPassed(treeHash())) {
  const r = run(process.execPath, ["app/scripts/check-all.mjs"]);
  if (r.status !== 0 && input.stop_hook_active) {
    // Claude was sent back once already. Don't hold it forever: tell the owner.
    const systemMessage = "pnpm check:all still fails: the work is not done.";
    console.log(JSON.stringify({ systemMessage }));
  } else if (r.status !== 0) {
    console.error(
      `pnpm check:all fails. Fix it, or say clearly that the work is not done.\n${r.stdout}${r.stderr}`,
    );
    process.exit(2);
  }
}
