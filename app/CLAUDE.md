# app

`src/` is the React UI (dashboard and settings in `index.html`, the overlay in `overlay.html`); `src-tauri/` is the Tauri shell.

## UI (`src/`)

- **Tokens only:** colors, radii, font sizes and fonts come from `src/styles/tokens.css` (`docs/DESIGN.md`). No raw values elsewhere.
- **The UI shows, Rust computes.** Never derive statistics from raw segments; ask for an aggregate.
- A component does one thing: loading and state in a hook, markup in small components. Many props mean it does too much.
- `strict` TypeScript, no `any`. Commands are called only through the typed wrappers in `src/api/`. Their types are generated from Rust: never edit `generated.ts`, run `pnpm types:update`.
- Logic lives in plain `.ts` functions with tests next to them.
- Everything works by keyboard, with a visible focus.

## Design first (`design/`)

- **New or changed UI is shown in the design first and built only after the owner approves it** (owner, Dec 29).
- `pnpm design` (http://localhost:1430) runs the real screens in a browser with made-up data in place of Rust: `design/data/` makes it, `design/fake/` answers every command (a new command fails the type check until it has an answer). `/small.html` is the overlay, `/small.html?widget` the tray widget, `?empty` a new install. The buttons at the bottom right switch the data: lots of it, a new install (`?empty`), slow answers (`?slow`), Ledger, no motion. **A proposal the owner has not approved** goes to `design/next/` (git-ignored) under the paths of `src/`: the design shows it instead of the app's files, the app does not; once approved it moves to `src/`. Restart `pnpm design` after adding a file there; check its types with `pnpm exec tsc -p design/next --noEmit`.
- "Mark (Alt+M)" on the page saves a rectangle and a note to `design/notes.json` (ignored by git). When the owner says to fix, read it, fix, and remove the notes that are done.
- Never put real data there: the repo is public.

## Shell (`src-tauri/`)

- Commands are thin: check the arguments, call the crates, return a DTO. No statistics or rules here.
- Commands are `async` (checked). Database, registry and file work goes through `commands::blocking`. `Tracker::stats_reader` is for statistics, `live_reader` for what has to answer at once; never take `writer` on the main thread. In the UI, a command that changes something is sent with `change` (`src/api/error.ts`), which keeps the order.
- A new command goes into `handler.rs`, `command_names.rs` and the capability of the window that calls it.
- `pnpm tauri dev` is the dev flavour. Never open or change the prod data folder.

## Scripts (`scripts/`)

Plain Node with `// @ts-check`, typechecked and linted like the UI. The code rules are in `scripts/quality/`, the Claude Code hooks in `scripts/hooks/`.
