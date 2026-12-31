// @ts-check
// `pnpm ext:store` packs `browser-extension/` for the Chrome Web Store into
// `releases/store/` (task P.4, docs/STORE.md). The `key` is left out: the
// store refuses it in the first upload and gives the item a key of its own.
import { spawnSync } from "node:child_process";
import {
  cpSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const root = resolve(import.meta.dirname, "..", "..");
const out = join(root, "releases", "store");
const copy = mkdtempSync(join(tmpdir(), "tracker-store-"));
try {
  cpSync(join(root, "browser-extension"), copy, { recursive: true });
  const path = join(copy, "manifest.json");
  /** @type {{version: string, key?: string}} */
  const manifest = JSON.parse(readFileSync(path, "utf8"));
  delete manifest.key;
  writeFileSync(path, JSON.stringify(manifest, null, 2) + "\n");

  mkdirSync(out, { recursive: true });
  const zip = join(out, `activity-tracker-extension-${manifest.version}.zip`);
  rmSync(zip, { force: true });
  // The tar of Windows writes zip files; the one of Git Bash does not.
  const tar = join(process.env.SystemRoot ?? "", "System32", "tar.exe");
  const files = readdirSync(copy).filter((f) => !f.startsWith("."));
  const packed = spawnSync(tar, ["-a", "-c", "-f", zip, "-C", copy, ...files], {
    encoding: "utf8",
  });
  if (packed.status !== 0) throw new Error(packed.stderr);
  console.log(zip);
} finally {
  rmSync(copy, { recursive: true, force: true });
}
