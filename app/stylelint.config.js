// @ts-check
// Sizes of text and corners come from src/styles/tokens.css (AUDIT U6, U7).
// Old raw values are listed in quality/baseline.json; see docs/QUALITY.md.

/** A font size may shrink with its card: `min(var(--font-size-…), 11cqi)`. */
const FONT_SIZE = ["/^(min\\()?var\\(--font-size-[\\w-]+\\)/", "inherit"];
const RADIUS = ["/^((var\\(--radius-[\\w-]+\\)|0)\\s*)+$/", "inherit"];

/** @type {import("stylelint").Config} */
export default {
  // An old value belongs on the list, not behind a comment.
  ignoreDisables: true,
  rules: {
    "declaration-property-value-allowed-list": {
      "font-size": FONT_SIZE,
      // The short form would hide a size.
      font: ["inherit"],
      "/^border(-\\w+)*-radius$/": RADIUS,
    },
  },
};
