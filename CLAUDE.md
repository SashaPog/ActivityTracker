# Activity Tracker

A personal Windows desktop app that tracks focused attention (apps, browser tabs, games) with active / passive / AFK / away states. All data stays local.

- Spec: `docs/SPEC.md` (the source of truth)
- Task list: `docs/TASKS.md`
- Design system: `docs/DESIGN.md`. All UI uses its tokens (`app/src/styles/tokens.css`); no raw colors, radii or fonts elsewhere.
- Original idea: `IDEA.md`

## Stack
- **Rust** (edition 2024): `tracker-core` library; `windows`, `rusqlite` (bundled), `serde`, `tracing`.
- **Tauri 2** app in `app/src-tauri`. One process: the trackers run in threads and the app lives in the tray.
- **UI:** React 19 + TypeScript + Vite, `pnpm`; ECharts for charts.
- **Browser extension:** Chromium MV3, plain JS (`// @ts-check`), no build step. It talks to the app via Native Messaging → the `native-host` relay → a named pipe.
- **Target:** Windows 10/11 only.

## Repo structure
- `tracker-core/`: model, collector (merging + AFK state machine), privacy, categories, db, stats. Win32 code goes in `src/platform/windows/`.
- `native-host/`: tiny stdio ⇄ named-pipe relay binary (added in phase 4).
- `app/src-tauri/`: Tauri commands, tray, window lifecycle.
- `app/src/`: React UI. Typed `invoke` wrappers go in `app/src/api/`.
- `browser-extension/`: MV3 extension.
- `devtools/`: dev-only helpers (copy-prod-db, measure-queries), not shipped.
- `docs/`: spec, tasks, design, release steps (`RELEASE.md`).

## Commands (from the repo root unless noted)
```
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace               # needs app/dist: run `pnpm build` in app/ first on a fresh clone
cd app && pnpm install && pnpm typecheck && pnpm lint && pnpm test   # `pnpm format` fixes Prettier issues
cd app && pnpm tauri dev              # run the dev flavour (own data dir; never prod); writes browser-extension-dev/ first
cd app && pnpm ext:dev                # only the dev extension copy; reload it in chrome://extensions when it says it changed
cd app && pnpm db:copy-prod           # copy the prod DB into dev (dev app must be quit)
cd app && pnpm licenses:update          # after a dependency change: THIRD-PARTY-NOTICES.txt (needs cargo-about); licenses:check only checks
cd app && pnpm db:measure              # query times on a temporary copy of the dev DB, as it is and grown to a year
```

## Workflow
- **Work one task from `docs/TASKS.md` at a time.** After each task, run fmt, clippy, the build and the tests (plus the pnpm checks once they exist), and fix any failures before moving on. Then tick the task and commit it (see Git).
- Do not start the next task or phase unprompted. Report what changed and how the "done when" check was verified, including any manual check left for the owner.
- If the spec is wrong or unclear, update `docs/SPEC.md` in the same change and say so. Do not silently diverge.
- Keep end-of-task reports short: what changed, what I should check, decisions needed.
- Save tokens: read big files by section (`grep -n`, then a line range), not whole; filter test and build output to the summary and failures; check library APIs in the installed sources (`app/node_modules`, `~/.cargo/registry`) rather than from memory or the web.

## Git
- **Commit after every finished task**, once fmt, clippy, the build and the tests pass and the task is ticked. One commit per task, including its `docs/` changes; the message starts with the task number (e.g. `2.5: overlap invariant property test`).
- **Never leave files untracked.** Every new file is committed with its task; anything that must not be committed goes in `.gitignore` instead. `git status` is clean after each task.
- Never commit `dist/`, `target/`, `*.db` or `.idea/workspace.xml` (all gitignored). Do commit `proptest-regressions/`.
- **No push** unless asked.
- **Never `rm -rf $VAR/*`** in a shell: an empty variable deletes from the root. Use `"${VAR:?}"/*` or a literal path.
- **Commit before risky edits.** Before running a script that rewrites files (bulk search/replace, codemods, formatters over many files), commit or stash so the change can be reviewed and reverted.
- Work that is not a task from `docs/TASKS.md` (e.g. review fixes) gets a task entry first, so every commit still starts with a task number.

## Releases
- **Every release must be shareable** (standing owner rule): the owner may give any release to someone else at any time, and others run older ones. Each release:
  - installs on a fresh Windows 10/11 user account without admin rights, setup or dev tools;
  - upgrades from **any** older release, not only the previous one, keeping the data and making the backup;
  - contains nothing of the owner's PC (paths, user names, apps, test data) and nothing dev-only;
  - looks intentional on an empty DB (first run, no extension), without errors;
  - explains the extension setup inside the app (Settings → Tracking).
- Follow `docs/RELEASE.md` and run its "Shareable release" checklist for every release. Report how each point was checked, and say what was not.
- After each release, copy the installer to `releases/<version>/` (gitignored, outside `target/`). Never overwrite or rebuild a released installer.

## Coding rules
- **Keep logic pure and testable.**
  - The collector, state machine, privacy rules, categories and stats take plain structs and a `Clock`; no Win32 calls in them.
  - Win32 code goes only in `platform/windows/`, behind `cfg(windows)`.
- **Tests are required** for segment merging, AFK/state transitions, privacy filtering and stats queries. Use `FakeClock` and in-memory SQLite.
- **Privacy:**
  - Privacy rules are applied before storage.
  - Never log titles, URLs or rule patterns (log ids/lengths only).
  - Never add network calls, telemetry, remote fonts or CDNs.
- **Performance:** keep the sampler tick cheap (~1 ms): cache per pid, no per-tick allocations of note. Budget: < 50 MB RAM with the dashboard closed, near-zero CPU.
- **Rust:**
  - No `unwrap`/`expect` outside tests and startup. Errors use `thiserror`.
  - Every `unsafe` block gets a `// SAFETY:` comment.
- **DB:**
  - Schema changes only via new numbered migrations. Never edit applied ones.
  - Times are UTC epoch ms.
- **TS:**
  - `strict` mode; no `any`.
  - UI never computes stats from raw segments; ask Rust for aggregates.
