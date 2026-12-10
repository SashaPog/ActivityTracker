// @ts-check
// `pnpm tauri …` runs the Tauri CLI; `pnpm tauri dev` always adds the dev
// flavour overlay (SPEC §10.1), so development never runs as prod.
import { spawnSync } from "node:child_process";

const DEV_CONFIG = "src-tauri/tauri.dev.conf.json";
const args = process.argv.slice(2);
const hasConfig = args.some((a) => a === "--config" || a === "-c");
if (args[0] === "dev" && !hasConfig) {
  args.splice(1, 0, "--config", DEV_CONFIG);
}
const result = spawnSync("tauri", args, { stdio: "inherit", shell: true });
process.exit(result.status ?? 1);
