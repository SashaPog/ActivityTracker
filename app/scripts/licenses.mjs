// @ts-check
// Third-party notices of everything that ships (task R.0.8, SPEC §10.1):
// the crates in the two programs, the npm packages and fonts in the UI, and
// the few parts no package manager lists.
//
// `pnpm licenses:update` writes THIRD-PARTY-NOTICES.txt. It needs cargo-about:
//   cargo install --locked cargo-about --features cli
// `pnpm licenses:check` (also part of `release:check`) needs no extra tool: it
// fails when the file does not list exactly the packages that ship now.
import { spawnSync } from "node:child_process";
import {
  existsSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const app = resolve(import.meta.dirname, "..");
const root = resolve(app, "..");
export const NOTICES = join(app, "THIRD-PARTY-NOTICES.txt");
const CRATES = ["app/src-tauri", "native-host"];
const OWN = /^(activity-tracker|native-host|tracker-[a-z]+)$/;
const TARGET = "x86_64-pc-windows-msvc";
const RULE = "=".repeat(78);
const LISTED = "Components:";

/**
 * @typedef {{name: string, version: string, license: string, url: string}} Component
 * @typedef {{id: string, text: string, component: Component}} Text
 */

/** @param {string} path */
const read = (path) =>
  readFileSync(path, "utf8")
    .replace(/^\uFEFF/, "")
    .replaceAll("\r\n", "\n");

/**
 * @param {string} command
 * @param {string[]} args
 * @param {string} cwd
 */
function run(command, args, cwd) {
  const r = spawnSync([command, ...args].join(" "), {
    cwd,
    shell: true,
    encoding: "utf8",
    maxBuffer: 1 << 28,
  });
  if (r.status !== 0) throw new Error(`${command} failed:\n${r.stderr}`);
  return r.stdout;
}

/**
 * The license and notice files of a package.
 * @param {string} dir
 * @returns {string[]}
 */
function licenseFiles(dir) {
  const names = readdirSync(dir, { withFileTypes: true });
  const files = names
    .filter((f) => f.isFile() && /^(licen[cs]e|copying|notice)/i.test(f.name))
    .filter((f) => !f.name.endsWith(".spdx"))
    .map((f) => join(dir, f.name));
  const more = join(dir, "licenses");
  if (existsSync(more)) {
    files.push(...readdirSync(more).map((name) => join(more, name)));
  }
  return files.sort();
}

/** The npm packages bundled into the UI, the fonts among them. */
function npmPackages() {
  /** @typedef {{name: string, versions: string[], paths: string[], license: string, homepage?: string}} Listed */
  const listed = /** @type {Record<string, Listed[]>} */ (
    JSON.parse(run("pnpm", ["licenses", "list", "--prod", "--json"], app))
  );
  return Object.values(listed)
    .flat()
    .flatMap((p) =>
      p.versions.map((version, i) => ({
        dir: p.paths[i] ?? "",
        component: {
          name: p.name,
          version,
          license: p.license,
          url: p.homepage ?? `https://www.npmjs.com/package/${p.name}`,
        },
      })),
    );
}

/** Parts without a package: hand-kept, change rarely. */
function otherParts() {
  const mit = read(join(root, "LICENSE")).replace(
    /^Copyright .*$/m,
    "Copyright (c) The Rust Project Developers",
  );
  /** @type {Text[]} */
  const parts = [
    {
      id: "MIT",
      text: mit,
      component: {
        name: "Rust standard library",
        version: "",
        license: "MIT OR Apache-2.0",
        url: "https://github.com/rust-lang/rust",
      },
    },
    {
      id: "BSD-3-Clause",
      text: read(join(app, "scripts", "licenses", "webview2-loader.txt")),
      component: {
        name: "Microsoft WebView2 Loader",
        version: "",
        license: "BSD-3-Clause",
        url: "https://www.nuget.org/packages/Microsoft.Web.WebView2",
      },
    },
    {
      id: "Public domain",
      text: "SQLite is in the public domain: https://www.sqlite.org/copyright.html",
      component: {
        name: "SQLite",
        version: "",
        license: "Public domain",
        url: "https://www.sqlite.org",
      },
    },
  ];
  return parts;
}

/** @typedef {{name: string, version: string, authors: string[], license: string | null, repository: string | null, manifest_path: string}} Crate */
/** @typedef {{id: string, text: string, source_path: string | null, used_by: {crate: Crate}[]}} License */

/**
 * What cargo-about finds for the program in `dir`.
 * @param {string} dir
 * @returns {License[]}
 */
function aboutLicenses(dir) {
  // cargo-about refuses to write to a pipe on Windows.
  const out = mkdtempSync(join(tmpdir(), "licenses-"));
  const file = join(out, "about.json");
  run(
    "cargo",
    [
      "about generate --offline --locked --fail --format json",
      `-c about.toml -m ${dir}/Cargo.toml -o "${file}"`,
    ],
    root,
  );
  const about = /** @type {{licenses: License[]}} */ (JSON.parse(read(file)));
  rmSync(out, { recursive: true });
  return about.licenses;
}

/**
 * The license's blank form with the crate's authors filled in.
 * @param {string} form
 * @param {Crate} crate
 */
function filledIn(form, crate) {
  const who =
    crate.authors.map((a) => a.replace(/\s*<.*>/, "")).join(", ") ||
    `the authors of ${crate.name}`;
  return form.replace(/(Copyright \(c\)) <year>.*/i, `$1 ${who}`);
}

/**
 * The texts of one license of one crate, its notice files first. Where
 * cargo-about found no text in the crate, `license.text` is the blank form;
 * then the crate's own files are used, or the form is filled in.
 * @param {License} license
 * @param {Crate} crate
 * @returns {Text[]}
 */
function textsOf({ id, text, source_path }, crate) {
  const component = {
    name: crate.name,
    version: crate.version,
    license: crate.license ?? id,
    url: crate.repository ?? `https://crates.io/crates/${crate.name}`,
  };
  const files = licenseFiles(dirname(crate.manifest_path));
  const isNotice = (/** @type {string} */ f) => /notice[^/\\]*$/i.test(f);
  const notices = files
    .filter(isNotice)
    .map((f) => ({ id: "Notice", text: read(f), component }));
  if (source_path !== null) return [...notices, { id, text, component }];
  const own = files.filter((f) => !isNotice(f));
  const short = id.split("-")[0]?.toLowerCase() ?? id;
  const named = own.filter((f) => f.toLowerCase().endsWith(short));
  const chosen = named.length > 0 ? named : own;
  const found = chosen.length > 0 ? chosen.map(read) : [filledIn(text, crate)];
  return [...notices, ...found.map((t) => ({ id, text: t, component }))];
}

/**
 * The texts of the crates in both programs.
 * @returns {Text[]}
 */
function crateTexts() {
  return CRATES.flatMap(aboutLicenses).flatMap((license) =>
    license.used_by
      .filter(({ crate }) => !OWN.test(crate.name))
      .flatMap(({ crate }) => textsOf(license, crate)),
  );
}

/** @param {Component} c */
const title = (c) => `${c.name} ${c.version}`.trim();

/** @param {Iterable<string>} items */
const sorted = (items) =>
  [...new Set(items)].sort((a, b) =>
    a.toLowerCase() < b.toLowerCase() ? -1 : 1,
  );

function generate() {
  const texts = [...otherParts(), ...crateTexts()];
  for (const { dir, component } of npmPackages()) {
    const files = licenseFiles(dir);
    if (files.length === 0) throw new Error(`${dir}: no license file`);
    for (const f of files) {
      texts.push({ id: component.license, text: read(f), component });
    }
  }
  // Equal texts once, with everything they apply to.
  /** @type {Map<string, {ids: Set<string>, text: string, users: Set<string>}>} */
  const groups = new Map();
  for (const { id, text, component } of texts) {
    const key = text.replace(/\s+/g, " ").trim();
    const group = groups.get(key) ?? { ids: new Set(), text, users: new Set() };
    group.ids.add(id);
    group.users.add(title(component));
    groups.set(key, group);
  }
  const body = [...groups.values()]
    .map((g) => {
      const text = g.text
        .split("\n")
        .map((line) => line.trimEnd())
        .join("\n")
        .replace(/^\n+|\n+$/g, "");
      return `${RULE}\n${sorted(g.ids).join(", ")}\nUsed by: ${sorted(g.users).join(", ")}\n\n${text}\n`;
    })
    .sort();
  const list = sorted(
    texts.map(({ component: c }) => `- ${title(c)} | ${c.license} | ${c.url}`),
  );
  return `Activity Tracker

${read(join(root, "LICENSE")).trim()}

${RULE}
Third-party software

Activity Tracker contains the software listed here, under the licenses that
follow. The source code of each component is available at its address.
Generated by "pnpm licenses:update"; do not edit.

${LISTED}
${list.join("\n")}

${body.join("\n")}`;
}

/**
 * What ships now, from the lock files: `name version`.
 * @param {string} edges which crates count, as `cargo tree -e` takes them
 */
function shipped(edges) {
  const tree = run(
    "cargo",
    [
      `tree --locked -e ${edges} --prefix none`,
      `--target ${TARGET} -p activity-tracker -p native-host`,
    ],
    root,
  );
  const crates = [...tree.matchAll(/^(\S+) v(\S+)/gm)]
    .filter((m) => !OWN.test(m[1] ?? ""))
    .map((m) => `${String(m[1])} ${String(m[2])}`);
  const others = [
    ...npmPackages().map((p) => p.component),
    ...otherParts().map((p) => p.component),
  ];
  return new Set([...crates, ...others.map(title)]);
}

/**
 * Why the notices don't fit what ships; empty when they do.
 * @returns {string[]}
 */
export function problems() {
  if (!existsSync(NOTICES)) return ["THIRD-PARTY-NOTICES.txt is missing"];
  const notices = read(NOTICES);
  const list = notices.split(`\n${LISTED}\n`)[1]?.split("\n\n")[0] ?? "";
  const listed = new Set(
    list.split("\n").map((l) => l.replace(/^- /, "").split(" | ")[0] ?? ""),
  );
  // Macros run at build time only: cargo-about lists most of them, which does
  // no harm, but only what is in the programs has to be there.
  const needed = shipped("normal,no-proc-macro");
  const known = shipped("normal");
  const found = [
    ...[...needed].filter((c) => !listed.has(c)).map((c) => `${c}: missing`),
    ...[...listed].filter((c) => !known.has(c)).map((c) => `${c}: not used`),
  ];
  if (!notices.includes(read(join(root, "LICENSE")).trim())) {
    found.push("LICENSE changed");
  }
  if (/<year>|<owner>|<copyright holders>/i.test(notices)) {
    found.push("a license without its copyright holder");
  }
  return found;
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  if (!process.argv.includes("--check")) {
    writeFileSync(NOTICES, generate());
  }
  const found = problems();
  if (found.length > 0) {
    console.error(
      `THIRD-PARTY-NOTICES.txt: run "pnpm licenses:update"\n- ${found.join("\n- ")}`,
    );
    process.exit(1);
  }
  console.log("THIRD-PARTY-NOTICES.txt lists everything that ships");
}
