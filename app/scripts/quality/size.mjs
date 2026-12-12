// @ts-check
// Sizes the linters don't limit: files, structs, types and components. They
// are what makes a "god object" (AUDIT D1). And commands that aren't async.
// Explained in docs/QUALITY.md.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { GENERATED, repoFiles, ROOT } from "./repo.mjs";
import { rustShape } from "./rust-shape.mjs";
import { isTestFile, lineCount, tsShape } from "./ts-shape.mjs";

/**
 * @typedef {import("./repo.mjs").Finding} Finding
 * @typedef {import("./rust-shape.mjs").RustFile} RustFile
 */

export const LIMITS = {
  /** Lines of a Rust file, tests not counted. */
  rustFile: 400,
  /** Lines of a TypeScript or JavaScript file, test files not counted. */
  scriptFile: 350,
  cssFile: 400,
  structFields: 12,
  /** Methods of a type, all its impl blocks together. */
  implMethods: 15,
  componentProps: 8,
};

/**
 * @param {string} rule
 * @param {number} limit
 * @param {{file: string, name: string, line: number, value: number}} at
 * @returns {Finding[]}
 */
function over(rule, limit, at) {
  if (at.value <= limit) return [];
  const message = `${at.name}: ${String(at.value)} (limit ${String(limit)})`;
  return [{ rule: `size/${rule}`, message, ...at }];
}

/** @param {string} file @param {number} limit @param {number} value */
function fileOver(file, limit, value) {
  const name = file.split("/").at(-1) ?? file;
  return over("max-file-lines", limit, { file, name, line: 1, value });
}

/** @param {RustFile[]} files */
export function rustSizes(files) {
  return [
    ...files.flatMap((f) => fileOver(f.file, LIMITS.rustFile, f.lines)),
    ...files.flatMap((f) =>
      f.structs
        .filter((s) => !s.test)
        .flatMap(({ name, line, fields }) =>
          over("max-struct-fields", LIMITS.structFields, {
            ...{ file: f.file, name, line, value: fields },
          }),
        ),
    ),
    ...methodsPerType(files).flatMap((t) =>
      over("max-impl-methods", LIMITS.implMethods, t),
    ),
  ];
}

/**
 * A command that isn't async blocks the tray and every window (AUDIT P2).
 * @param {RustFile[]} files
 * @returns {Finding[]}
 */
export const syncCommands = (files) =>
  files.flatMap(({ file, sync_commands }) =>
    sync_commands.map(({ name, line }) => ({
      ...{ rule: "rust/async-command", file, name, line, value: 1 },
      message: "a Tauri command has to be async: others run on the main thread",
    })),
  );

/**
 * One entry per type and crate, at its largest impl block: splitting a type
 * over several blocks doesn't make it smaller.
 * @param {RustFile[]} files
 */
function methodsPerType(files) {
  /** @type {Map<string, {file: string, name: string, line: number, value: number, largest: number}>} */
  const types = new Map();
  for (const { file, impls } of files) {
    for (const { name, line, methods, test } of impls) {
      if (test) continue;
      const key = `${file.split("/src/")[0] ?? ""} ${name}`;
      const seen = types.get(key) ?? { value: 0, largest: -1 };
      const value = seen.value + methods;
      const here = { file, name, line, value, largest: methods };
      types.set(
        key,
        "file" in seen && seen.largest >= methods ? { ...seen, value } : here,
      );
    }
  }
  return [...types.values()].map(({ file, name, line, value }) => ({
    ...{ file, name, line, value },
  }));
}

/** @param {string} file */
function scriptSizes(file) {
  const { lines, components } = tsShape(file);
  return [
    ...fileOver(file, LIMITS.scriptFile, lines),
    ...components.flatMap(({ name, line, props }) =>
      over("max-component-props", LIMITS.componentProps, {
        ...{ file, name, line, value: props },
      }),
    ),
  ];
}

/** @param {string} file */
const cssSizes = (file) =>
  fileOver(
    file,
    LIMITS.cssFile,
    lineCount(readFileSync(join(ROOT, file), "utf8")),
  );

/** @param {string[]} [only] check only these files */
export function sizeFindings(only) {
  const wanted = (/** @type {string} */ file) => !only || only.includes(file);
  const rust = !only || only.some((f) => f.endsWith(".rs"));
  return [
    ...(rust ? [...rustSizes(rustShape()), ...syncCommands(rustShape())] : []),
    ...repoFiles("*.ts", "*.tsx", "*.js", "*.mjs")
      .filter((f) => wanted(f) && !isTestFile(f) && f !== GENERATED)
      .flatMap(scriptSizes),
    ...repoFiles("*.css").filter(wanted).flatMap(cssSizes),
  ].filter((f) => wanted(f.file));
}
