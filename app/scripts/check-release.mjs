// @ts-check
// `pnpm release:check`, after `pnpm tauri build`: the parts of the
// "shareable release" checklist (docs/RELEASE.md) a script can check. Reads
// the built files only; it starts and installs nothing.
//
// With `--source` (part of `pnpm check:all`) it skips the installer and the
// programs, which only exist after a release build.
import { spawnSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { homedir, hostname, userInfo } from "node:os";
import { join, resolve } from "node:path";
import { problems as hookProblems } from "./installer-hooks.mjs";
import { NOTICES, problems as licenseProblems } from "./licenses.mjs";

const root = resolve(import.meta.dirname, "..", "..");
const release = join(root, "target", "release");
const sourceOnly = process.argv.includes("--source");
/** @type {string[]} */
const problems = [];

/** @param {string} path */
const text = (path) => readFileSync(join(root, path), "utf8");

/** The manifests of the crates that ship. */
function ownManifests() {
  const crates = readdirSync(join(root, "crates"), { withFileTypes: true })
    .filter((f) => f.isDirectory())
    .map((f) => `crates/${f.name}/Cargo.toml`);
  return ["app/src-tauri/Cargo.toml", "native-host/Cargo.toml", ...crates];
}

// One version everywhere: Rust has it once, in the workspace.
/** @type {Record<string, string | undefined>} */
const versions = {};
for (const f of [
  "app/src-tauri/tauri.conf.json",
  "app/package.json",
  "browser-extension/manifest.json",
]) {
  const json = /** @type {{version?: string}} */ (JSON.parse(text(f)));
  versions[f] = json.version;
}
versions["Cargo.toml"] = /^version = "(.+)"/m.exec(text("Cargo.toml"))?.[1];
for (const crate of ownManifests()) {
  if (!/^version\.workspace = true/m.test(text(crate))) {
    problems.push(`${crate}: version.workspace = true is missing`);
  }
}
const version = versions["app/src-tauri/tauri.conf.json"];
for (const [f, v] of Object.entries(versions)) {
  if (v !== version) problems.push(`${f}: version ${String(v)}`);
}

const installer = join(
  release,
  "bundle",
  "nsis",
  `Activity Tracker_${String(version)}_x64-setup.exe`,
);
if (!sourceOnly && !existsSync(installer)) {
  problems.push(`no installer: ${installer}`);
}

// The installer keeps "Start with Windows" over an upgrade (task F.1.2).
if (!sourceOnly) problems.push(...hookProblems());

// Nothing of this PC in what is shipped, and no runtime a fresh Windows
// does not have.
const email = spawnSync("git", ["config", "user.email"], { encoding: "utf8" });
const personal = [
  homedir(),
  `\\Users\\${userInfo().username}`,
  `/Users/${userInfo().username}`,
  root,
  hostname(),
  email.stdout.trim(),
].filter((s) => s !== "");
const runtimes = ["vcruntime140", "msvcp140"];

/** @param {string} path */
function scan(path) {
  const bytes = readFileSync(path);
  const ascii = bytes.toString("latin1").toLowerCase();
  // Both alignments: a UTF-16 string may start at an odd offset.
  const wide = [bytes, bytes.subarray(1)]
    .map((b) => b.toString("utf16le").toLowerCase())
    .join("\n");
  const has = (/** @type {string} */ s) =>
    ascii.includes(s.toLowerCase()) || wide.includes(s.toLowerCase());
  for (const s of personal) if (has(s)) problems.push(`${path}: has "${s}"`);
  if (path.endsWith(".exe")) {
    for (const dll of runtimes) {
      if (ascii.includes(`${dll}.dll`)) problems.push(`${path}: needs ${dll}`);
    }
  }
}

const extension = join(root, "browser-extension");
const files = readdirSync(extension, { recursive: true, withFileTypes: true })
  .filter((f) => f.isFile())
  .map((f) => join(f.parentPath, f.name));
const programs = sourceOnly ? [] : ["activity-tracker.exe", "native-host.exe"];
for (const exe of programs) {
  const path = join(release, exe);
  if (existsSync(path)) files.push(path);
  else problems.push(`not built: ${path}`);
}
files.push(join(root, "LICENSE"), NOTICES);
files.forEach(scan);
// Licenses of everything in it (task R.0.8).
for (const p of licenseProblems()) problems.push(`licenses: ${p}`);
if (!/FLAVOUR = "prod"/.test(text("browser-extension/flavour.js"))) {
  problems.push("browser-extension/flavour.js is not the prod one");
}

// The whole folder ships, so nothing for developers may be in it.
for (const f of files.filter((f) => f.endsWith(".md"))) {
  problems.push(`${f}: a doc would ship with the extension`);
}

if (problems.length > 0) {
  console.error(`Not shareable:\n- ${problems.join("\n- ")}`);
  process.exit(1);
}
console.log(`${String(version)}: ${String(files.length)} shipped files OK`);
if (!sourceOnly) console.log(installer);
