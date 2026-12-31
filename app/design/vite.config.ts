import { existsSync } from "node:fs";
import { readFile, writeFile } from "node:fs/promises";
import type { IncomingMessage } from "node:http";
import { dirname, resolve } from "node:path";
import { defineConfig, normalizePath, type Plugin } from "vite";
import react from "@vitejs/plugin-react";

const NOTES = resolve(import.meta.dirname, "notes.json");

async function readNotes(): Promise<{ id: number }[]> {
  try {
    return JSON.parse(await readFile(NOTES, "utf8")) as { id: number }[];
  } catch {
    return [];
  }
}

async function body(request: IncomingMessage): Promise<string> {
  let text = "";
  for await (const part of request) text += String(part);
  return text;
}

/** GET lists the marks, POST adds one, DELETE removes one by `?id=`. */
async function answer(request: IncomingMessage): Promise<unknown> {
  let notes = await readNotes();
  if (request.method === "GET") return notes;
  if (request.method === "POST") {
    const note = JSON.parse(await body(request)) as object;
    const id = Math.max(0, ...notes.map((n) => n.id)) + 1;
    notes.push({ ...note, id });
  } else {
    const id = Number(
      new URL(request.url ?? "", "http://x").searchParams.get("id"),
    );
    notes = notes.filter((n) => n.id !== id);
  }
  await writeFile(NOTES, `${JSON.stringify(notes, null, 2)}\n`);
  return notes;
}

const notes: Plugin = {
  name: "design-notes",
  configureServer(server) {
    server.middlewares.use("/__notes", (request, response) => {
      void answer(request).then((found) => {
        response.setHeader("content-type", "application/json");
        response.end(JSON.stringify(found));
      });
    });
  },
};

const SRC = `${normalizePath(resolve(import.meta.dirname, "../src"))}/`;
const NEXT = `${normalizePath(resolve(import.meta.dirname, "next"))}/`;

/** The proposed version of a file of `src/`, if `next/` has one. */
function proposed(id: string): string | null {
  const path = id.split("?")[0] ?? id;
  const next = path.startsWith(SRC) ? NEXT + path.slice(SRC.length) : null;
  return next !== null && existsSync(next) ? next : null;
}

/**
 * A proposal the owner has not approved yet lives in `next/` (git-ignored),
 * under the paths of `src/`: the design shows it, the app does not.
 */
const proposal: Plugin = {
  name: "design-proposal",
  enforce: "pre",
  resolveId(source, importer) {
    // Vite asks again with the found path, then with its web address.
    const path = source.replace(/^\/@fs\//, "");
    const from = importer && path.startsWith(".") ? dirname(importer) : "";
    const id = normalizePath(resolve(from, path));
    // Files that only the proposal has; Vite finds the others itself.
    return (
      ["", ".ts", ".tsx"]
        .map((end) => id + end)
        .find((path) => !existsSync(path) && proposed(path)) ?? null
    );
  },
  async load(id) {
    const next = proposed(id);
    if (next === null) return null;
    this.addWatchFile(next);
    return readFile(next, "utf8");
  },
};

/** `pnpm design`: the app's screens with made-up data, never built. */
export default defineConfig({
  root: import.meta.dirname,
  plugins: [proposal, react(), notes],
  clearScreen: false,
  server: {
    port: 1430,
    strictPort: true,
    // The repo: the popup lives in `browser-extension/`.
    fs: { allow: [resolve(import.meta.dirname, "../..")] },
    watch: { ignored: ["**/notes.json"] },
  },
});
