# Activity Tracker

A personal Windows desktop app (10/11) that tracks focused attention (apps, browser tabs, games) with active / passive / AFK / away states. All data stays local.

**Stack:** Rust 2024 (`crates/`, `native-host`), Tauri 2 (`app/src-tauri`), React 19 + TypeScript + Vite (`app/src`, `pnpm`), a Chromium MV3 extension in plain JS (`browser-extension`). `devtools/` is not shipped.

## Where things are
- `docs/SPEC.md`: what the app does, the source of truth: the core, and a table of which file in `docs/spec/` holds which section (§). Read only the part you need. `docs/TASKS.md`: tasks and the handoff note. `docs/ARCHITECTURE.md`: how the code is built today.
- `docs/QUALITY.md`: code rules, limits, checks, hooks. `docs/AUDIT.md`: known problems by ID.
- `docs/IDEAS.md`: the owner's ideas for later, not tasks; never build from it.
- `docs/DESIGN.md`: design system. `docs/RELEASE.md`: release steps. `docs/PERF.md`: measurements. `docs/STORE.md`: the Chrome Web Store. `docs/CLEAN-PC.md`: the check on a clean PC.
- `docs/guide/`: the guide for beginners, a site (`docs/SUMMARY.md` is its sidebar).
- Rules per area: `crates/CLAUDE.md`, `app/CLAUDE.md`, `.claude/rules/browser-extension.md` (not in the extension's folder: that folder ships).

## Checks (in `app/`)
```
pnpm check:all        # everything; must pass before a task is done
pnpm check:fast       # format, sizes, copies, lints of changed files (~5 s)
pnpm quality:update   # after fixing an old violation: takes it off the list
pnpm format           # Prettier; `cargo fmt` for Rust
pnpm tauri dev        # run the dev flavour (own data folder, never prod)
pnpm docs:build       # the guide: builds it, checks links and quoted code
pnpm licenses:update  # after a dependency change (needs cargo-about)
```
Other scripts (dev DB copy, query times, dev extension): `docs/QUALITY.md`. On a fresh clone run `pnpm install` first.

## Workflow
- **One task from `docs/TASKS.md` at a time.** Then `pnpm check:all`, tick the task, commit. Don't start the next task or phase unprompted.
- Work that is not a task gets a task entry first.
- If the spec is wrong or unclear, update it (`docs/SPEC.md`, `docs/spec/`) in the same change and say so. Never diverge silently.
- End-of-task report, short: what changed, how "done when" was verified, what the owner should check or decide.
- Save tokens: read big files by section, filter build and test output, check library APIs in the installed sources (`app/node_modules`, `~/.cargo/registry`).

## Code rules
Limits and reasons are in `docs/QUALITY.md`; the checks enforce most of them.
- **Small functions and files.** One function does one step; one module has one responsibility. Too long means split by meaning, not by line count.
- **No deep nesting.** Return early, or move the inner block into a named function.
- **No duplication.** One fact (a rule, name, list or SQL condition) is written in one place.
- **Pure logic, thin edges.** Decisions take plain values and a `Clock`; Win32, Tauri and the DOM stay at the edge.
- **Traits only** with two implementations or as a test seam. No patterns, layers or options "just in case".
- **Never add to `quality/baseline.json`,** raise a limit or silence a lint to get past a check. Fix the code, or ask the owner.
- Tests are required for logic: merging, state transitions, privacy, statistics.

## Privacy
- Privacy rules apply before storage. Never log titles, URLs or rule patterns (ids and lengths only).
- No network calls, telemetry, remote fonts or CDNs.
- **No real data in the repo** (it is public): never use a site, address, window title or name from the prod or dev database, logs or the owner's screenshots in tests, fixtures, docs or commit messages. Use made-up or well-known examples (`example.com`, `reddit.com`).

## Git
- One commit per task, with its docs; the message starts with the task number (`2.5: overlap invariant property test`).
- `git status` is clean after each task: every new file is committed or ignored. Never commit `dist/`, `target/`, `*.db`; do commit `proptest-regressions/`.
- **No push** unless asked.
- Commit before running a script that rewrites many files.
- **Never `rm -rf $VAR/*`** in a shell: an empty variable deletes from the root. Use `"${VAR:?}"/*` or a literal path.

## Releases
**Every release must be shareable** (standing owner rule): anyone may get it, others run older ones. It
- installs on a fresh Windows 10/11 account without admin rights or tools;
- upgrades from **any** older release, with the data kept and backed up;
- holds nothing of the owner's PC and nothing dev-only;
- looks intentional on an empty DB, and explains the extension setup in the app.

Follow `docs/RELEASE.md`, run its checklist and report each point, also what was not checked. Copy the installer to `releases/<version>/`; never overwrite or rebuild a released one.
