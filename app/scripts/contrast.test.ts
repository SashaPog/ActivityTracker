import { describe, expect, it } from "vitest";
import { readFileSync } from "node:fs";

const tokensText = readFileSync(
  new URL("../src/styles/tokens.css", import.meta.url),
  "utf8",
);

/** The light theme comes last (P.2), before it the main window's values (DS.2). */
const [darkText = "", lightText = ""] = tokensText.split(
  ':root[data-theme="light"]',
);
const [baseText = "", mainText = ""] = darkText.split(
  ':root[data-window="main"]',
);

/** Hex tokens by name (colours written as `#rrggbb`); a later one wins. */
function hexTokens(text: string): Map<string, string> {
  const map = new Map<string, string>();
  for (const m of text.matchAll(/(--[\w-]+):\s*(#[0-9a-f]{6})\b/gi)) {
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

interface Look {
  name: string;
  tokens: Map<string, string>;
  /** Where any text sits. */
  surfaces: string[];
  /** Under a chosen control only: the text of `CHOSEN_TEXT` sits there. */
  chosen: string[];
}

const LOOKS: Look[] = [
  {
    name: "overlay and popup",
    tokens: hexTokens(baseText),
    surfaces: [
      "--bg",
      "--sidebar",
      "--card",
      "--raised",
      "--track",
      "--nav-current",
    ],
    chosen: [],
  },
  {
    name: "main window",
    tokens: new Map([...hexTokens(baseText), ...hexTokens(mainText)]),
    surfaces: ["--bg", "--sidebar", "--card"],
    chosen: ["--raised", "--track", "--nav-current"],
  },
  {
    // Also the tray window and the popup.
    name: "light theme",
    tokens: new Map([...hexTokens(baseText), ...hexTokens(lightText)]),
    surfaces: ["--bg", "--sidebar", "--card"],
    chosen: ["--raised", "--track", "--nav-current"],
  },
];

/** The names of the colors a part of the file gives a value. */
const colorNames = (text: string) =>
  [...text.matchAll(/(--[\w-]+):\s*(?:#|rgb)/g)].map((m) => m[1]);

/** The same on both backgrounds: white on their own colors. */
const SHARED = /^--(site-\d+|on-color)$/;

it("a tag in a color is readable in the light theme", () => {
  const light = hexTokens(lightText);
  const raised = light.get("--raised") ?? "";
  for (const name of ["--link", "--danger"])
    expect(contrast(light.get(name) ?? "", raised)).toBeGreaterThanOrEqual(4.5);
});

it("the light theme leaves out no color (P.2)", () => {
  const light = new Set(colorNames(lightText));
  const missing = colorNames(darkText).filter(
    (name) => !light.has(name) && !SHARED.test(name),
  );
  expect(missing).toEqual([]);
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
  "--warning",
  "--now-text",
];
const CHOSEN_TEXT = ["--text", "--text-strong", "--text-secondary"];
const SHAPES = [
  "--state-active",
  "--state-passive",
  "--state-afk",
  "--state-away",
  "--state-desktop",
];

it("measures a known pair", () => {
  expect(contrast("#000000", "#ffffff")).toBeCloseTo(21, 0);
  expect(contrast("#777777", "#ffffff")).toBeGreaterThan(4.4);
});

describe.each(LOOKS)("contrast of the tokens, $name (R.17.8)", (look) => {
  const color = (name: string) => {
    const v = look.tokens.get(name);
    if (v === undefined) throw new Error(`${name} is not a #rrggbb token`);
    return v;
  };
  const pairs = [
    ...TEXT.flatMap((fg) => look.surfaces.map((bg) => [fg, bg])),
    ...CHOSEN_TEXT.flatMap((fg) => look.chosen.map((bg) => [fg, bg])),
  ];

  it.each(pairs)("text %s on %s is at least 4.5:1", (fg, bg) => {
    expect(contrast(color(fg), color(bg))).toBeGreaterThanOrEqual(4.5);
  });

  const shapes = SHAPES.flatMap((fg) =>
    ["--track", "--card"].map((bg) => [fg, bg]),
  );
  it.each(shapes)("shape %s on %s is at least 3:1", (fg, bg) => {
    expect(contrast(color(fg), color(bg))).toBeGreaterThanOrEqual(3);
  });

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
