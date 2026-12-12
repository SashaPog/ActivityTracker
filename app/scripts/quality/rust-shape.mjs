// @ts-check
// Sizes of the Rust code, measured by `devtools/code-shape`.
import { output, repoFiles } from "./repo.mjs";

/**
 * @typedef {import("./repo.mjs").FnShape} FnShape
 * @typedef {object} RustFile
 * @property {string} file
 * @property {number} lines without tests
 * @property {FnShape[]} fns
 * @property {{name: string, line: number, fields: number, test: boolean}[]} structs
 * @property {{name: string, line: number, methods: number, test: boolean}[]} impls
 * @property {{name: string, line: number}[]} sync_commands
 */

/** @type {RustFile[] | undefined} */
let cache;

/** Every Rust file. Always all of them: the methods of a type are spread. */
export function rustShape() {
  cache ??= /** @type {RustFile[]} */ (
    JSON.parse(
      output("cargo", [
        ...["run", "-q", "-p", "code-shape", "--"],
        ...repoFiles("*.rs"),
      ]),
    )
  );
  return cache;
}
