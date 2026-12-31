// @ts-check
// `pnpm icons` makes every icon of the app and the extension from
// `src-tauri/icons/icon.svg`. Up to 32 px, where the tray and the browser's
// toolbar are, from `icon-small.svg`: the same ring, thicker.
import { spawnSync } from "node:child_process";
import {
  copyFileSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const app = resolve(import.meta.dirname, "..");
const icons = join(app, "src-tauri", "icons");
const extension = join(app, "..", "browser-extension", "icons");
const SMALL = [16, 24, 32];
const LARGE = [48, 64, 256];

/**
 * @param {string} source
 * @param {string} out
 * @param {number[]} sizes PNG sizes; none: Tauri's own set
 */
function render(source, out, sizes) {
  const cli = join(app, "node_modules", "@tauri-apps", "cli", "tauri.js");
  const only = sizes.length > 0 ? ["-p", sizes.join(",")] : [];
  const args = [cli, "icon", join(icons, source), "-o", out, ...only];
  const run = spawnSync(process.execPath, args, { encoding: "utf8", cwd: app });
  if (run.status !== 0) throw new Error(run.stderr);
}

/**
 * A Windows icon file: a table of the pictures, then the PNG files.
 * @param {{size: number, png: Buffer}[]} pictures
 */
function ico(pictures) {
  const head = Buffer.alloc(6 + 16 * pictures.length);
  head.writeUInt16LE(1, 2);
  head.writeUInt16LE(pictures.length, 4);
  let offset = head.length;
  pictures.forEach(({ size, png }, i) => {
    const at = 6 + 16 * i;
    head.writeUInt8(size % 256, at); // 0 means 256
    head.writeUInt8(size % 256, at + 1);
    head.writeUInt16LE(1, at + 4);
    head.writeUInt16LE(32, at + 6);
    head.writeUInt32LE(png.length, at + 8);
    head.writeUInt32LE(offset, at + 12);
    offset += png.length;
  });
  return Buffer.concat([head, ...pictures.map((p) => p.png)]);
}

const work = mkdtempSync(join(tmpdir(), "tracker-icons-"));
try {
  const [set, small, large] = ["set", "small", "large"].map((d) =>
    join(work, d),
  );
  render("icon.svg", set, []);
  render("icon-small.svg", small, SMALL);
  render("icon.svg", large, LARGE);

  // The files Tauri made before, so nothing for phones.
  for (const f of readdirSync(icons).filter((f) => !f.endsWith(".svg")))
    copyFileSync(join(set, f), join(icons, f));
  const png = (/** @type {string} */ dir, /** @type {number} */ size) => ({
    size,
    png: readFileSync(join(dir, `${size}x${size}.png`)),
  });
  copyFileSync(join(small, "32x32.png"), join(icons, "32x32.png"));
  // 32 first: Tauri takes the first one for the tray and the window.
  const pictures = [
    ...[32, 16, 24].map((s) => png(small, s)),
    ...LARGE.map((s) => png(large, s)),
  ];
  writeFileSync(join(icons, "icon.ico"), ico(pictures));

  copyFileSync(join(small, "32x32.png"), join(extension, "32.png"));
  copyFileSync(join(set, "128x128.png"), join(extension, "128.png"));
} finally {
  rmSync(work, { recursive: true, force: true });
}
