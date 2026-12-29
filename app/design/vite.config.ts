import { readFile, writeFile } from "node:fs/promises";
import type { IncomingMessage } from "node:http";
import { resolve } from "node:path";
import { defineConfig, type Plugin } from "vite";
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

/** `pnpm design`: the app's screens with made-up data, never built. */
export default defineConfig({
  root: import.meta.dirname,
  plugins: [react(), notes],
  clearScreen: false,
  server: {
    port: 1430,
    strictPort: true,
    fs: { allow: [resolve(import.meta.dirname, "..")] },
    watch: { ignored: ["**/notes.json"] },
  },
});
