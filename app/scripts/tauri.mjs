// @ts-check
// `pnpm tauri …` runs the Tauri CLI.
// - `dev` always adds the dev flavour overlay (SPEC §10.1), so development
//   never runs as prod, writes the dev extension copy (`ext-dev.mjs`, so
//   `browser-extension-dev/` is never stale) and builds the native host (debug) first: the app
//   registers `target/debug/native-host.exe` (SPEC §7.1).
// - `build` builds the native host (release) first and adds the bundle
//   overlay, which ships it and the browser extension with the installer.
import { spawnSync } from "node:child_process";

const DEV_CONFIG = "src-tauri/tauri.dev.conf.json";
const BUNDLE_CONFIG = "src-tauri/tauri.bundle.conf.json";
const args = process.argv.slice(2);
const hasConfig = args.some((a) => a === "--config" || a === "-c");

/** @param {string[]} cargoArgs */
function buildHost(cargoArgs) {
  const r = spawnSync("cargo", ["build", "-p", "native-host", ...cargoArgs], {
    stdio: "inherit",
    shell: true,
    cwd: "..",
  });
  if (r.status !== 0) process.exit(r.status ?? 1);
}

if (args[0] === "dev") {
  await import("./ext-dev.mjs");
  buildHost([]);
  if (!hasConfig) args.splice(1, 0, "--config", DEV_CONFIG);
} else if (args[0] === "build") {
  buildHost(["--release"]);
  if (!hasConfig) args.splice(1, 0, "--config", BUNDLE_CONFIG);
}
const result = spawnSync("tauri", args, { stdio: "inherit", shell: true });
process.exit(result.status ?? 1);
