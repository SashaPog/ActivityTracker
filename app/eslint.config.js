// @ts-check
// Every finding fails `pnpm lint`, warnings too, unless it is an old one listed
// in quality/baseline.json. The limits are explained in docs/QUALITY.md.
// Patterns start with `**/`: the checks run ESLint from the repo root, so that
// `browser-extension/` is linted too; an editor runs it from `app/`.
import js from "@eslint/js";
import prettier from "eslint-config-prettier";
import reactHooks from "eslint-plugin-react-hooks";
import sonarjs from "eslint-plugin-sonarjs";
import globals from "globals";
import tseslint from "typescript-eslint";

const counted = { skipBlankLines: true, skipComments: true };

/** The UI modules: one folder each in `app/src/modules/` (task R.17.2). */
const UI_MODULES = [
  "core",
  "browser",
  "background",
  "categories",
  "overlay",
  "privacy",
  "reports",
  "timeline",
];

/**
 * A UI module never imports another module; the shell (nav, settings, the
 * dashboard) reaches them only through `src/modules/index.ts`. Shared parts
 * live outside `modules/`.
 */
function moduleWalls() {
  const inModules = UI_MODULES.map((name) => ({
    files: [`**/src/modules/${name}/**/*.{ts,tsx}`],
    rules: {
      "no-restricted-imports": [
        "error",
        {
          patterns: [
            {
              group: UI_MODULES.filter((o) => o !== name).flatMap((o) => [
                `**/modules/${o}`,
                `**/modules/${o}/**`,
                `../${o}`,
                `../${o}/**`,
              ]),
              message:
                "A UI module does not import another module: move what both need out of src/modules/ (docs/QUALITY.md).",
            },
          ],
        },
      ],
    },
  }));
  const outside = {
    files: ["**/src/**/*.{ts,tsx}"],
    ignores: ["**/src/modules/**"],
    rules: {
      "no-restricted-imports": [
        "error",
        {
          patterns: [
            {
              group: ["**/modules/*/**"],
              message:
                "Go through src/modules/index.ts: the shell does not know a module's files.",
            },
          ],
        },
      ],
    },
  };
  return [...inModules, outside];
}

export default tseslint.config(
  {
    ignores: [
      "**/dist",
      "**/src-tauri",
      "**/node_modules",
      "**/api/generated.ts",
      // Not in the repo: a proposal is linted once it moves to src/.
      "**/design/next",
    ],
  },
  { linterOptions: { reportUnusedDisableDirectives: "error" } },
  {
    files: ["**/*.{ts,tsx}"],
    extends: [
      js.configs.recommended,
      ...tseslint.configs.strictTypeChecked,
      reactHooks.configs.flat.recommended,
    ],
    languageOptions: {
      ecmaVersion: 2020,
      globals: globals.browser,
      parserOptions: {
        project: ["./tsconfig.json", "./tsconfig.node.json"],
        tsconfigRootDir: import.meta.dirname,
      },
    },
    rules: {
      "@typescript-eslint/no-explicit-any": "error",
      "@typescript-eslint/restrict-template-expressions": [
        "error",
        { allowNumber: true },
      ],
    },
  },
  {
    files: ["**/*.config.{js,ts}", "**/scripts/**/*.mjs"],
    extends: [js.configs.recommended],
    languageOptions: { globals: globals.node },
  },
  {
    files: ["**/browser-extension/*.js"],
    extends: [js.configs.recommended],
    languageOptions: {
      globals: { ...globals.browser, ...globals.webextensions },
    },
  },
  {
    files: ["**/*.{ts,tsx,js,mjs}"],
    plugins: { sonarjs },
    rules: {
      complexity: ["error", 10],
      "max-depth": ["error", 3],
      "max-params": ["error", 4],
      "max-nested-callbacks": ["error", 3],
      "max-lines-per-function": ["error", { max: 60, ...counted }],
      "no-nested-ternary": "error",
      "sonarjs/cognitive-complexity": ["error", 10],
      "sonarjs/no-duplicate-string": ["error", { threshold: 4 }],
      "sonarjs/no-identical-functions": ["error", 3],
      "sonarjs/no-duplicated-branches": "error",
      "sonarjs/no-all-duplicated-branches": "error",
      "sonarjs/no-identical-conditions": "error",
      "sonarjs/no-identical-expressions": "error",
      "sonarjs/no-collapsible-if": "error",
      "sonarjs/no-redundant-boolean": "error",
    },
  },
  {
    // A component is mostly markup.
    files: ["**/*.tsx"],
    rules: { "max-lines-per-function": ["error", { max: 100, ...counted }] },
  },
  {
    // A test may be long and repeat its data; it still has to be simple.
    files: ["**/*.test.{ts,tsx}"],
    rules: {
      "max-lines-per-function": "off",
      "max-nested-callbacks": "off",
      "sonarjs/no-duplicate-string": "off",
    },
  },
  ...moduleWalls(),
  prettier,
);
