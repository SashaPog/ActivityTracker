# app

`src/` is the React UI (dashboard and settings in `index.html`, the overlay in `overlay.html`); `src-tauri/` is the Tauri shell.

## UI (`src/`)

- **Tokens only:** colors, radii, font sizes and fonts come from `src/styles/tokens.css` (`docs/DESIGN.md`). No raw values elsewhere.
- **The UI shows, Rust computes.** Never derive statistics from raw segments; ask for an aggregate.
- A component does one thing: loading and state in a hook, markup in small components. Many props mean it does too much.
- `strict` TypeScript, no `any`. Commands are called only through the typed wrappers in `src/api/`. Their types are generated from Rust: never edit `generated.ts`, run `pnpm types:update`.
- Logic lives in plain `.ts` functions with tests next to them.
- Everything works by keyboard, with a visible focus.

## Shell (`src-tauri/`)

- Commands are thin: check the arguments, call `tracker-core`, return a DTO. No statistics or rules here.
- New commands are `async` (checked); the old sync ones run on the main thread (AUDIT P2). An async command that borrows a `State<'_, T>` has to return a `Result`.
- `pnpm tauri dev` is the dev flavour. Never open or change the prod data folder.

## Scripts (`scripts/`)

Plain Node with `// @ts-check`, typechecked and linted like the UI. The code rules are in `scripts/quality/`, the Claude Code hooks in `scripts/hooks/`.
