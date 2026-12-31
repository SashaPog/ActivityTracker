# Code quality: rules and checks

Refactor step 2. The rules keep what [`AUDIT.md`](AUDIT.md) found from coming back: new code has to follow them, old violations are on a list that can only get shorter.

## Commands (in `app/`)

| Command | Does |
|---|---|
| `pnpm check:all` | Every check below. About 15–50 s, longer after a change to dependencies |
| `pnpm check:fast` | Formatting, sizes, copies, ESLint and stylelint on changed files. About 5 s |
| `pnpm quality [clippy] [eslint] [jscpd] [knip] [size] [stylelint]` | Only the code rules, or some of them |
| `pnpm quality:update` | Takes fixed violations off the list |
| `pnpm types:update` | Writes the TypeScript types again after a change to a Rust type the UI gets, and the totals that the dashboard's own addition is tested against |
| `pnpm docs:serve`, `pnpm docs:build` | The developer guide as a site, see [below](#the-guide) |
| `pnpm hooks:install` | Optional: `check:fast` before each commit. Off again: `git config --unset core.hooksPath` |

`check:all` runs `cargo fmt`, Clippy, all Rust tests, ESLint, stylelint, Prettier, the three typechecks, Vitest, jscpd, knip, the size check, and the source part of the release check (versions, licenses, the extension's files). It shows the output of failed steps only, and one failure doesn't stop the others.

**Not in it:** the installer and programs, which exist only after `pnpm tauri build` (`pnpm release:check` without `--source`, see [`RELEASE.md`](RELEASE.md)), the UI bundle (built only if `app/dist` is missing), and the six tests that need a desktop.

Other scripts: `pnpm db:copy-prod` (prod DB into dev; quit the dev app first), `pnpm db:measure` (query times on a copy of the dev DB, as it is and grown to a year), `pnpm perf sources` (what each Win32 source costs), `pnpm perf` (old and new build compared; only before 0.5.1 and 0.5.2 and, shorter, after step 5, see `docs/PERF.md`), `pnpm ext:dev` (the dev copy of the extension), `pnpm ext:store` (the zip for the Chrome Web Store, `docs/STORE.md`), `pnpm icons` (all icons from the drawings in `src-tauri/icons/`), `pnpm licenses:check`.

`cargo clippy` alone also shows the old violations as warnings; `pnpm quality clippy` shows only what is new.

**Disk space:** Cargo never deletes old builds, so `target/` grows with every change. With `pnpm tauri dev` stopped, `cargo clean` deletes it all; the next build takes some minutes, and `pnpm docs:build` compiles its tools again.

## Rules and limits

The limits were set where nearly all of today's code already fits, so that what breaks them stands out. They are starting points: the owner can change them.

### Rust (Clippy: `Cargo.toml`, `clippy.toml`)

| Rule | Limit | Why |
|---|---|---|
| `too_many_lines` | 60 lines per function | Fits on one screen. Clippy's own 100 finds only the worst |
| `cognitive_complexity` | 10 | Branches a reader has to keep in mind |
| `too_many_arguments` | 5 | More usually means a missing struct |
| `excessive_nesting` | 5, with the impl block and the function counted | A method may nest three blocks, a free function four. It was 4 at first; that pushed toward artificial tiny functions |
| `fn_params_excessive_bools` | 3 | Flags make calls unreadable |
| `unwrap_used`, `expect_used`, `panic`, `indexing_slicing`, `todo`, `unimplemented` | none | A panic ends tracking (R2, R9) |
| `undocumented_unsafe_blocks` | none | Our `SAFETY` rule |
| `dbg_macro` | none | Left-over debugging |
| `wildcard_imports`, `enum_glob_use` | none | Shows where a name comes from |
| `match_same_arms`, `redundant_clone`, `manual_let_else`, `map_unwrap_or`, `if_not_else`, `unnecessary_wraps`, `unused_self` and a few more | none | Simpler code with the same meaning |

The other pedantic lints stay off: they ask for docs or attributes on every item (`must_use_candidate`, `missing_errors_doc`), or are mostly wrong here (`needless_pass_by_value` on Tauri commands, the `cast_*` family on SQLite integers).

### TypeScript and JavaScript (ESLint: `app/eslint.config.js`)

Covers the UI, the scripts and, new in this step, the extension.

| Rule | Limit | Why |
|---|---|---|
| `max-lines-per-function` | 60; 100 in `.tsx` | A component is mostly markup |
| `complexity` / `sonarjs/cognitive-complexity` | 10 / 10 | Number of paths / how hard they are to follow |
| `max-depth`, `max-nested-callbacks` | 3 | Nesting |
| `max-params` | 4 | Use an object with names |
| `sonarjs/no-duplicate-string` | 3 times (4 is an error) | Make it a constant |
| `sonarjs/no-identical-functions`, `no-duplicated-branches` and similar | none | Copies inside a file |
| `no-nested-ternary` | none | Use `if` or a function |
| `react-hooks` (recommended set) | none | Missing dependencies are errors too |

### CSS (stylelint: `app/stylelint.config.js`)

| Rule | Allowed | Why |
|---|---|---|
| `stylelint/font-size` | `var(--font-size-…)`, also inside `min(…)`; `inherit` | Themes and scaling change one file (U6) |
| `stylelint/border-radius` | `var(--radius-…)`, `0`, `inherit` | Same (U7) |
| `stylelint/font` | `inherit` | The short form would hide a size |

Covers the app, the overlay and the extension's popup; `tokens.css` is where the values are. A missing size is added there (and in `docs/DESIGN.md`), after looking for one that fits. `stylelint-disable` comments have no effect.

### UI modules (`app/src/modules/`)

| Rule | Why |
|---|---|
| `no-restricted-imports` in `moduleWalls` (`eslint.config.js`): a file in `modules/<a>/` does not import `modules/<b>/` | A module can be switched off or removed without touching another (A1) |
| The same rule outside `modules/`: only `modules/index.ts` may be imported | Nav, Settings and the dashboard know the list, not a module's files |

What two modules need goes outside `modules/` (`shell/`, `dashboard/`, `settings/`, `api/`). A new module is a folder with a `manifest.ts(x)`, a line in `modules/index.ts` and its name in `UI_MODULES` of the config.

### Copies (jscpd)

Any copy of **5 lines and 50 tokens** is a finding. Two copies in different crates or files count too. `browser-extension/tokens.css` is an allowed copy; a test keeps it equal (U9).

### Unused code (knip: `app/knip.config.js`)

In `app/`: no file, export, exported type or npm package that nothing uses, and no package that is used but not listed. Something used only in its own file loses its `export`; something used only by a test may keep it. Rules are named by kind, such as `knip/exports`.

Not covered: Rust (the compiler reports unused private items, but not `pub` ones) and the extension, whose files the browser loads by name.

### Sizes (`app/scripts/quality/size.mjs`)

| Rule | Limit | Why |
|---|---|---|
| Lines per Rust file, tests not counted | 400 | Nearly all modules fit; the rest do several jobs |
| Lines per TypeScript or JavaScript file | 350 | Same |
| Lines per CSS file | 400 | One area per file |
| Fields per struct | 12 | `Collector` had 27 before R.12 |
| Methods per type, all its impl blocks in the crate together | 15 | `Collector` had 39 before R.12. Splitting the impl block doesn't help |
| Props per React component | 8 | More means it does several things |

Rust is measured by `devtools/code-shape`, which parses the code; TypeScript by its own parser.

The same step checks one more rule:

| Rule | Limit | Why |
|---|---|---|
| `rust/async-command` | none | Every `#[tauri::command]` is an `async fn` or `#[tauri::command(async)]`. Tauri runs any other on the main thread, where a slow one freezes the tray and all windows (P2) |

It sees only the signature: work with the database, the registry or files also has to go through `commands::blocking`, or it blocks one of Tauri's few async threads.

### Coverage (task T.1.2)

`pnpm coverage:ui` (interface and extension) and `pnpm coverage:rust` (needs
`cargo install --locked cargo-llvm-cov` and `rustup component add
llvm-tools-preview`) say which lines the tests run. A report to find untested
rules, not a check with a limit.

| Lines, Dec 23 | Before T.1.2 | After |
| --- | --- | --- |
| Rust | 86 % | 86 % |
| Interface and extension | 74 % (without the extension) | 86 % |

Most of what Rust's tests don't run is the edge: calls into Windows and Tauri
(tray, overlay windows, commands, the start steps) and the measuring tools in
`devtools/`. The manual checklist in `docs/TESTING.md` covers the edge.

### Types shared by Rust and the UI

`app/src/api/generated.ts` holds the TypeScript types of everything commands take or return and events carry. `ts-rs` makes them from the Rust types, names and comments included; it is a test dependency and doesn't ship. A Rust test (`ts_types.rs`) fails while the file is out of date, and after `pnpm types:update` the typecheck shows each place in the UI that no longer fits. The other code rules don't apply to the file.

A new type gets `#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "…"))]` (in `crates/`: `feature = "ts"` instead of `test`). The type of a new command or event also goes on the list in `ts_types.rs`; what it contains follows by itself.

Still by hand, in `app/src/api/`: which command has which name, arguments and result (task R.16.2), and the error codes.

### Tests

Test code may be long, repeat data, `unwrap`, and have many asserts. Nesting, parameters and (in TypeScript) complexity still count. In Rust, test code is everything under `#[cfg(test)]`, `#[test]`, a `tests/` folder or a file `tests.rs`; in TypeScript, `*.test.ts(x)`.

**Pages and hooks (R.17.1):** a test file that draws components is `*.test.tsx` and starts with `// @vitest-environment jsdom`; it uses `@testing-library/react` (development packages, not shipped). The api module is replaced with `vi.mock("../api", …)`, so no test needs Tauri. Time is a fake clock, answers are given by the test.

**No result may depend on real time or on how busy the PC is.** No `sleep` to let another thread catch up: use `FakeClock`, call the step yourself (`Sampler::tick`), or wait for the event. A wait has the limit `HANG` (60 s), which only ends a test that hangs.

#### Recorded days

`collector/tests/recorded.rs` plays 1,000 random days from fixed seeds into the collector and compares what it stored and showed with `recorded/days.txt`, written by the collector of 0.5.0. The file starts with the cases the days contain, and on how many days: pending time, passive signals and the cap, away, gaps and clock changes, pause, browser tabs, incognito and windows nobody owns, background layers. For every day it holds totals and fingerprints of all rows, names and live snapshots; the first 12 days are written in full.

| When | Do |
|---|---|
| A day differs and shouldn't | Run the test with `RECORDED_DAY=<number>` here and on the last good commit, and compare the two `target/recorded-day-<number>.txt` |
| The behavior is meant to change (owner's OK) | First the proof: run it with `RECORDED_DAYS=trace:days-old` before the change and `trace:days-new` after it, then `pnpm days:compare days-old days-new` (fails if more than live snapshots differ). Then `RECORDED_DAYS=write`, in a commit of its own with that output |
| A new signal or rule | Add a step and its cases, then write the file again in a commit that leaves the collector alone |

`cargo test -p tracker-engine --lib recorded_days` runs only this test (about 15 s).

#### A generated year

`tracker-stats/src/tests/large_history.rs` checks the statistics on a year of generated segments:

- **Results:** every total, list and detail list equals a plain sum in Rust over the same segments, for days, a week, a month and the year.
- **Work:** today and the last week take as many SQLite steps after a year as after 8 days (10 % more are allowed). Steps are counted, not time, so the result doesn't depend on the PC. A new query over a range belongs on the list `queries` there.

The same holds for days long ago: they take at most twice the steps of today. What counts at all is tested in `tests/what_counts.rs`: a row that doesn't count is missing in every statistic; a new one belongs on its list `used_time`. Times on real data: `pnpm db:measure`.

## The guide

`docs/index.md`, `docs/guide/` and `docs/decisions/` are a site made with mdBook; `docs/SUMMARY.md` is its sidebar, `docs/site/` its settings and CSS. `app/scripts/docs.mjs` copies all that to `target/guide/`, adds the API docs (`cargo doc`) and builds it there.

- `pnpm docs:serve`: live preview at `http://localhost:3000`. More arguments go to `mdbook serve`, such as `-p 4000`.
- `pnpm docs:build`: writes `target/guide/book/index.html`, which opens without a server, and checks the result (`docs-check.mjs`): no dead link or anchor, nothing loaded from the network, every page in the sidebar with its "In short" and "Read next", and **quoted code still in its file**. Code is quoted as a line with only the file's name in backticks and a colon, an empty line, and the code block; a comment with only `…` stands for lines left out.

The first run compiles mdBook and its plugins, in fixed versions, into `target/docs-tools/`. mdBook stays at 0.4 until `mdbook-admonish` supports 0.5. `check:all` doesn't build the guide: a refactoring may leave a quote behind until task D.2.

## Old violations: `quality/baseline.json`

One line per violation: rule, file, function or type, value, and the finding in [`AUDIT.md`](AUDIT.md). The check fails when

- code breaks a rule and is not listed;
- a listed one gets worse: the 113 lines of `run` may not become 114;
- a listed one got better or is gone: run `pnpm quality:update`, which removes or lowers it and commits you to the new value;
- the list itself grew, in number or sum per rule, against **any** committed version.

`quality:update` never adds an entry or raises a value. It follows a function that only moved to another file. A function that was split must fit the limits.

**A new rule** may bring its own entries: add its name to `rules`. Doing that for a rule that already applies everywhere, raising a limit, or an `allow` in the code would get around the check; each needs the owner's OK.

Entries after R.13 (130 when the list was made, 2026-12-12; 19 left when the nesting limit went from 4 to 5; new rules brought their own):

| Rule | Entries |
|---|---|
| `stylelint/font-size` | 57 |
| `rust/async-command` | 24 |
| `knip/exports`, `knip/types` | 16, 2 |
| `size/max-file-lines` | 11 |
| `clippy::too_many_lines` | 10 |
| `complexity` | 10 |
| `jscpd` | 9 |
| `max-lines-per-function` | 6 |
| `clippy::indexing_slicing` | 6 |
| `clippy::too_many_arguments` | 6 |
| `no-nested-ternary` | 6 |
| `stylelint/border-radius` | 6 |
| `clippy::cognitive_complexity` | 4 |
| `sonarjs/cognitive-complexity` | 4 |
| `max-params` | 3 |
| `size/max-component-props` | 3 |
| `clippy::excessive_nesting` | 2 |
| `clippy::expect_used` | 1 |
| `max-depth` | 1 |
| `size/max-struct-fields` | 1 |
| Five small Clippy rules, 1–2 each | 7 |
| **All** | **195** |

`expect_used` is the one allowed `expect`, at startup; it can stay. Every other entry belongs to one task of R.10–R.19 in [`TASKS.md`](TASKS.md), which names it.

### What no rule catches

Some findings need a person, or a check still to be written: cyclic module dependencies (A2, A3), unused `pub` items in Rust (rest of C14), command names and arguments that differ between Rust and TypeScript (rest of T3), slow work inside an async command (P2), the same fact computed in different words (C1, C2), contrast and keyboard use (U2–U4).

## Hooks

### Claude Code (`.claude/settings.json`)

| When | Does | Time |
|---|---|---|
| After each edit of a file (`after-edit.mjs`) | Formats it (rustfmt or Prettier), then checks its sizes, and ESLint for scripts or stylelint for CSS. Findings go to Claude, which has to fix them. No Clippy: it needs the whole crate | Rust 1.5 s, TypeScript 4 s |
| When Claude ends its turn (`before-stop.mjs`) | `check:all`. If it fails, Claude is sent back once; if it still fails, the owner sees a warning | 0.3 s if this code already passed, else as `check:all` |

The second one compares a hash of all files with the last state that passed, so questions and docs cost nothing. It also runs when Claude stops halfway to ask something; it then reports unfinished code, which is correct but takes the time of a full check. Changes made by shell commands skip the first hook, not the second. `/hooks` in Claude Code shows them and can switch them off.

### Git (optional)

`.githooks/pre-commit` runs `check:fast`. It is off until `pnpm hooks:install`. `git commit --no-verify` skips it once.

**Styles by owner (R.17.6).** There is no global `App.css`. Each CSS file sits next to what it styles and is imported by that code: `styles/base.css` and `shell/shell.css` by `App.tsx`; `dashboard/{cards,blocks,timeline,nowbar}.css` by `Dashboard.tsx`; `modules/background/background.css` and `modules/browser/browser.css` by their cards; `settings/{settings,tracking}.css` by `SettingsScreen.tsx`. Sizes and radii come from tokens; the check allows no raw value outside `tokens.css`.
