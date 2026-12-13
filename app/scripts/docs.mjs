// @ts-check
// The developer guide as a site (task D.1, docs/QUALITY.md):
//   `pnpm docs:serve`  live preview; more arguments go to `mdbook serve`
//                      (`-p 4000`, or `-n 0.0.0.0` to read it on a phone)
//   `pnpm docs:build`  builds target/guide/book and checks it (docs-check.mjs)
// The first run compiles mdBook and its two plugins into target/docs-tools,
// in fixed versions; that takes some minutes and needs the network. The site
// itself loads nothing from it.
import { spawn, spawnSync } from "node:child_process";
import {
  cpSync,
  existsSync,
  mkdirSync,
  readFileSync,
  rmSync,
  watch,
  writeFileSync,
} from "node:fs";
import { delimiter, join } from "node:path";
import { checkSite } from "./docs-check.mjs";
import { ROOT } from "./quality/repo.mjs";

// mdbook-admonish doesn't support mdBook 0.5 yet.
const TOOLS = [
  "mdbook@0.4.52",
  "mdbook-mermaid@0.16.2",
  "mdbook-admonish@1.20.0",
];
const TOOLS_DIR = join(ROOT, "target", "docs-tools");
const DOCS = join(ROOT, "docs");
const SITE = join(ROOT, "target", "guide");
const PAGES = ["SUMMARY.md", "index.md", "guide", "decisions"];
/** Not part of the app. */
const NOT_IN_API = ["devtools", "code-shape"];

const MDBOOK = join(TOOLS_DIR, "bin", "mdbook");
// mdBook finds its plugins on the path. Windows spells it `Path`.
const PATH = [join(TOOLS_DIR, "bin"), process.env.PATH].join(delimiter);
// The API docs show private items too, so links to them are fine.
const RUSTDOCFLAGS = "-A rustdoc::private_intra_doc_links";
const env = { ...process.env, PATH, Path: PATH, RUSTDOCFLAGS };

/**
 * Runs a program with the docs tools on its path; a failure ends the script.
 * @param {string} command
 * @param {string[]} args
 * @param {string} [cwd]
 */
function must(command, args, cwd = ROOT) {
  const r = spawnSync(command, args, { cwd, env, stdio: "inherit" });
  if (r.status !== 0) process.exit(r.status ?? 1);
}

/** Without the network if they are there. */
function installTools() {
  const list = join(TOOLS_DIR, ".crates.toml");
  const installed = existsSync(list) ? readFileSync(list, "utf8") : "";
  const missing = TOOLS.filter(
    (tool) => !installed.includes(`"${tool.replace("@", " ")} `),
  );
  if (missing.length === 0) return;
  console.log(`Installing ${missing.join(", ")} (once, takes some minutes)`);
  must("cargo", ["install", "--locked", "--root", TOOLS_DIR, ...missing]);
}

/** Copies the pages; a file that is gone is gone in the copy too. */
function copyPages() {
  for (const name of PAGES.filter((p) => existsSync(join(DOCS, p)))) {
    const to = join(SITE, "src", name);
    rmSync(to, { recursive: true, force: true });
    cpSync(join(DOCS, name), to, { recursive: true });
  }
}

/** `cargo doc` of our crates, as part of the site. */
function addApiDocs() {
  const made = join(ROOT, "target", "doc");
  const skip = NOT_IN_API.flatMap((name) => ["--exclude", name]);
  const args = ["doc", "--quiet", "--workspace", "--no-deps", ...skip];
  rmSync(made, { recursive: true, force: true });
  must("cargo", [...args, "--document-private-items"]);
  cpSync(made, join(SITE, "src", "api"), { recursive: true });
}

function prepare() {
  installTools();
  rmSync(SITE, { recursive: true, force: true });
  mkdirSync(join(SITE, "src"), { recursive: true });
  cpSync(join(DOCS, "site"), SITE, { recursive: true });
  // mdBook ignores changes in ignored folders, and target/ is one.
  writeFileSync(join(SITE, ".gitignore"), "");
  must("mdbook-mermaid", ["install", "."], SITE);
  must("mdbook-admonish", ["install", "."], SITE);
  copyPages();
  addApiDocs();
}

/** mdBook watches the copy, so changes have to get there. */
function copyOnChange() {
  /** @type {NodeJS.Timeout | undefined} */
  let timer;
  watch(DOCS, { recursive: true }, () => {
    clearTimeout(timer);
    timer = setTimeout(copyPages, 200);
  });
}

function serve() {
  copyOnChange();
  const args = ["serve", ...process.argv.slice(3)];
  spawn(MDBOOK, args, { cwd: SITE, env, stdio: "inherit" }).on("exit", (code) =>
    process.exit(code ?? 1),
  );
}

function build() {
  must(MDBOOK, ["build"], SITE);
  const problems = checkSite(DOCS, join(SITE, "book"));
  for (const problem of problems) console.error(problem);
  if (problems.length > 0) process.exit(1);
  console.log(`Guide: ${join(SITE, "book", "index.html")}`);
}

prepare();
if (process.argv[2] === "serve") serve();
else build();
