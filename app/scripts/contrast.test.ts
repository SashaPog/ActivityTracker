import { describe, expect, it } from "vitest";
import { readFileSync } from "node:fs";

const tokensText = readFileSync(
  new URL("../src/styles/tokens.css", import.meta.url),
  "utf8",
);

/** Hex tokens of tokens.css by name (colours written as `#rrggbb`). */
function hexTokens(): Map<string, string> {
  const map = new Map<string, string>();
  for (const m of tokensText.matchAll(/(--[\w-]+):\s*(#[0-9a-f]{6})\b/gi)) {
    map.set(m[1], m[2]);
  }
  return map;
}

const channel = (v: number) =>
  v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;

/** WCAG relative luminance of `#rrggbb`. */
function luminance(hex: string): number {
  const [r = 0, g = 0, b = 0] = [1, 3, 5].map((i) =>
    channel(parseInt(hex.slice(i, i + 2), 16) / 255),
  );
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/** WCAG contrast ratio of two colours, 1..21. */
function contrast(a: string, b: string): number {
  const [hi = 0, lo = 0] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}

const tokens = hexTokens();
const color = (name: string) => {
  const v = tokens.get(name);
  if (v === undefined) throw new Error(`${name} is not a #rrggbb token`);
  return v;
};

/** Where text sits. */
const SURFACES = [
  "--bg",
  "--sidebar",
  "--card",
  "--raised",
  "--track",
  "--nav-current",
];

describe("contrast of the tokens (SPEC §9, R.17.8)", () => {
  it("measures a known pair", () => {
    expect(contrast("#000000", "#ffffff")).toBeCloseTo(21, 0);
    expect(contrast("#777777", "#ffffff")).toBeGreaterThan(4.4);
  });

  const TEXT = [
    "--text",
    "--text-secondary",
    "--muted",
    "--muted-control",
    "--faint",
    "--accent",
    "--link",
    "--danger",
    "--now-text",
  ];
  for (const fg of TEXT) {
    for (const bg of SURFACES) {
      it(`text ${fg} on ${bg} is at least 4.5:1`, () => {
        expect(contrast(color(fg), color(bg))).toBeGreaterThanOrEqual(4.5);
      });
    }
  }

  const SHAPES = [
    "--state-active",
    "--state-passive",
    "--state-afk",
    "--state-away",
    "--state-desktop",
  ];
  for (const fg of SHAPES) {
    for (const bg of ["--track", "--card"]) {
      it(`shape ${fg} on ${bg} is at least 3:1`, () => {
        expect(contrast(color(fg), color(bg))).toBeGreaterThanOrEqual(3);
      });
    }
  }

  it("disabled text is at least 3:1 on a card and a raised surface", () => {
    for (const bg of ["--card", "--raised"]) {
      expect(contrast(color("--disabled"), color(bg))).toBeGreaterThanOrEqual(
        3,
      );
    }
  });

  it("white on each site badge is at least 4.5:1", () => {
    for (let i = 1; i <= 10; i++) {
      const badge = color(`--site-${String(i)}`);
      expect(contrast("#ffffff", badge)).toBeGreaterThanOrEqual(4.5);
    }
  });
});
