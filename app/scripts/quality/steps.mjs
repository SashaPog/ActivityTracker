// @ts-check
// Runs the steps of `pnpm check:all` and tells how long each took.
import { spawn } from "node:child_process";
import { performance } from "node:perf_hooks";
import { ROOT } from "./repo.mjs";

/**
 * @typedef {{name: string, command: string, args: string[]}} Step
 * @typedef {{name: string, ok: boolean, seconds: number, text: string}} Result
 */

/** The end of a long output: failures and summaries are there. */
const TAIL = 60;

/** @param {Step} step @returns {Promise<Result>} */
function runStep({ name, command, args }) {
  const start = performance.now();
  return new Promise((resolve) => {
    const child = spawn(command, args, { cwd: ROOT });
    /** @type {Buffer[]} */
    const chunks = [];
    const keep = (/** @type {Buffer} */ chunk) => chunks.push(chunk);
    const done = (/** @type {boolean} */ ok) => {
      const seconds = (performance.now() - start) / 1000;
      resolve({ name, ok, seconds, text: Buffer.concat(chunks).toString() });
    };
    child.stdout.on("data", keep);
    child.stderr.on("data", keep);
    child.on("error", (e) => {
      chunks.push(Buffer.from(e.message));
      done(false);
    });
    child.on("close", (code) => {
      done(code === 0);
    });
  });
}

/** @param {Result} r */
function print({ name, ok, seconds, text }) {
  console.log(`${ok ? "ok  " : "FAIL"} ${name} (${seconds.toFixed(1)} s)`);
  if (!ok) console.log(text.trimEnd().split("\n").slice(-TAIL).join("\n"));
}

/**
 * Each chain runs its steps one after the other, next to the other chains. A
 * failure doesn't stop the rest: one run shows everything that is wrong.
 * @param {Step[][]} chains
 * @returns {Promise<boolean>} whether all passed
 */
export async function runChains(chains) {
  const start = performance.now();
  const results = await Promise.all(
    chains.map(async (steps) => {
      const passed = [];
      for (const step of steps) {
        const result = await runStep(step);
        print(result);
        passed.push(result.ok);
      }
      return passed;
    }),
  );
  const ok = results.flat().every(Boolean);
  const seconds = ((performance.now() - start) / 1000).toFixed(0);
  console.log(`${ok ? "All passed" : "Failed"} in ${seconds} s`);
  return ok;
}
