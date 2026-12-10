// The extension keys give the IDs the app registers (SPEC §7.1, task 4.4).
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { describe, expect, it } from "vitest";

describe("extension keys", () => {
  // Chrome's ID: the first 32 hex digits of SHA-256(public key DER), 0-f → a-p.
  const idOf = (key: string) =>
    createHash("sha256")
      .update(Buffer.from(key, "base64"))
      .digest("hex")
      .slice(0, 32)
      .replace(/./g, (c: string) => String.fromCharCode(97 + parseInt(c, 16)));

  it("match the IDs the app registers (tracker-core flavour.rs)", () => {
    const root = resolve(import.meta.dirname, "..", "..");
    const manifest = JSON.parse(
      readFileSync(join(root, "browser-extension", "manifest.json"), "utf8"),
    ) as { key: string };
    expect(idOf(manifest.key)).toBe("egnhcmfflkbnaklomgapkgdhcfpghbkb");
    const devScript = readFileSync(
      join(root, "app", "scripts", "ext-dev.mjs"),
      "utf8",
    );
    const devKey = /DEV_KEY =\s*"([^"]+)"/.exec(devScript)?.[1] ?? "";
    expect(idOf(devKey)).toBe("fmfgnfafdjfgjmpdknnoildfbpiigbod");
    const flavour = readFileSync(
      join(root, "tracker-core", "src", "flavour.rs"),
      "utf8",
    );
    expect(flavour).toContain(`"${idOf(manifest.key)}"`);
    expect(flavour).toContain(`"${idOf(devKey)}"`);
  });
});
