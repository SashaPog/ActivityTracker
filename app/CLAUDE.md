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

- Commands are thin: check the arguments, call the crates, return a DTO. No statistics or rules here.
- Commands are `async` (checked). Database, registry and file work goes through `commands::blocking`. `Tracker::stats_reader` is for statistics, `live_reader` for what has to answer at once; never take `writer` on the main thread. In the UI, a command that changes something is sent with `change` (`src/api/error.ts`), which keeps the order.
- A new command goes into `handler.rs`, `command_names.rs` and the capability of the window that calls it.
- `pnpm tauri dev` is the dev flavour. Never open or change the prod data folder.

## Scripts (`scripts/`)

Plain Node with `// @ts-check`, typechecked and linted like the UI. The code rules are in `scripts/quality/`, the Claude Code hooks in `scripts/hooks/`.
