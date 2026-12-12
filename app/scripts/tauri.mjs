// @ts-check
// `pnpm tauri …` runs the Tauri CLI.
// - `dev` always adds the dev flavour overlay (SPEC §10.1), so development
//   never runs as prod, writes the dev extension copy (`ext-dev.mjs`, so
//   `browser-extension-dev/` is never stale) and builds the native host (debug) first: the app
//   registers `target/debug/native-host.exe` (SPEC §7.1).
// - `build` builds the native host (release) first and adds the bundle
//   overlay, which ships it and the browser extension with the installer.
//   A release must run on any PC and say nothing of this one (task 5.9):
//   build paths are cut from the binaries, and the native host gets the C
//   runtime built in (Tauri does that for the app itself).
import { spawnSync } from "node:child_process";
import { homedir } from "node:os";
import { resolve } from "node:path";

const DEV_CONFIG = "src-tauri/tauri.dev.conf.json";
const BUNDLE_CONFIG = "src-tauri/tauri.bundle.conf.json";
const args = process.argv.slice(2);
const hasConfig = args.some((a) => a === "--config" || a === "-c");

/**
 * The environment of a release build: no path of this PC in the binaries.
 * @param {string[]} [flags] more rustc flags
 */
function releaseEnv(flags = []) {
  const rustflags = [
    `--remap-path-prefix=${homedir()}=~`,
    `--remap-path-prefix=${resolve("..")}=.`,
    ...flags,
  ];
  return { ...process.env, CARGO_ENCODED_RUSTFLAGS: rustflags.join("\x1f") };
}

/**
 * @param {string[]} cargoArgs
 * @param {NodeJS.ProcessEnv} [env]
 */
function buildHost(cargoArgs, env = process.env) {
  const r = spawnSync("cargo", ["build", "-p", "native-host", ...cargoArgs], {
    stdio: "inherit",
    shell: true,
    cwd: "..",
    env,
  });
  if (r.status !== 0) process.exit(r.status ?? 1);
}

let env = process.env;
if (args[0] === "dev") {
  await import("./ext-dev.mjs");
  buildHost([]);
  if (!hasConfig) args.splice(1, 0, "--config", DEV_CONFIG);
} else if (args[0] === "build") {
  buildHost(["--release"], releaseEnv(["-Ctarget-feature=+crt-static"]));
  env = releaseEnv();
  if (!hasConfig) args.splice(1, 0, "--config", BUNDLE_CONFIG);
}
const result = spawnSync("tauri", args, { stdio: "inherit", shell: true, env });
process.exit(result.status ?? 1);
