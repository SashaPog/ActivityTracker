# Code audit, before phase 6

Refactor step 1, 2026-12-12, at commit `f0a6329` (0.5.0). Findings only: no code was changed, and no new architecture or task list is proposed here. How the code is built: [`ARCHITECTURE.md`](ARCHITECTURE.md).

**Fixed since, in task R.0** (the findings below are kept as written): R1, R2 (panics are logged; no restart yet), R6, R10, O1, P1, P5, L1, L3, X2.

**Fixed in R.2.2:** T3 and the TypeScript half of C2 (types are generated from Rust); command names and arguments are left for R.16.2.

**New ones stopped in R.2:** P2 (a new command has to be async), U6 and U7 (raw sizes in CSS), C14 in TypeScript (unused exports). The old ones are listed in `quality/baseline.json`.

**Added in step 2:** S9–S11, C16 and C17, found by the new code rules ([`QUALITY.md`](QUALITY.md)); X4 (one command for all checks) is fixed there.

**Added in R.12:** R11.

**Planned in R.9:** every finding has a task or a reason, see [Where each finding goes](#where-each-finding-goes).

## Summary

**The code is sound; the way it is put together is not ready for optional features.** The logic is pure, well tested and careful with privacy. Three things need attention: query cost that grows with history, database and registry work on the main thread, and features wired by direct calls in every layer.

### Top 10

| # | Problem | Severity | Size | Details |
|---|---|---|---|---|
| 1 | Queries for "today" scan the whole history. After a synthetic year, one overlay second needs about 300 ms of queries | High | M | [P1, P5](#8-performance) |
| 2 | All 29 commands run on the main thread, so a slow query or registry read freezes the tray, windows and overlay | High | M | [P2](#8-performance) |
| 3 | If the database can't be opened (damaged, or from a newer version), the app disappears without a message | High | S | [R1](#5-rust) |
| 4 | Features are hard-wired: sources, services, commands, widgets, cards and settings can't be turned off | High | L | [A1](#4-architecture), [feature table](#features-as-modules) |
| 5 | `Collector` does about ten jobs in one struct: 27 fields, 999 lines without tests | High | L | [D1, D2](#3-design-principles) |
| 6 | The installer ships third-party code without its license texts, against the "shareable release" rule | High | S | [L1](#10-dependencies-and-licenses) |
| 7 | SPEC §10 promises that a crashed source restarts and that buffering is capped. Neither exists; any panic ends the app | Medium | M | [R2, R3](#5-rust) |
| 8 | Settings are plumbed by hand and applied in three different ways; dragging the opacity slider opens the database on every step | Medium | M | [A5](#4-architecture), [P4](#8-performance) |
| 9 | The same facts are computed or declared repeatedly: "used today" 4 times, state names and DTOs in 3–4 places | Medium | M | [C1, C2](#2-clean-code) |
| 10 | No React component is tested, and neither are app startup and browser registration | Medium | M | [T1, T2](#9-tests) |

### Health per area

| Area | Health | In one line |
|---|---|---|
| 1. Size and complexity | Fair | Few bad functions; a handful of oversized files and components |
| 2. Clean code | Good | 0.5 % copied code; the repetition is in concepts, not text |
| 3. Design principles | Fair | Pure core, but one god object and few seams |
| 4. Architecture | Weak for the goal | Works as one product; no feature can be removed cleanly |
| 5. Rust | Good | No `unwrap`, all `unsafe` justified; weak failure paths |
| 6. Our own rules | Good | Privacy rules hold, with one edge case; SPEC drifted in about ten places |
| 7. Security | Good | Pipe and CSP are solid; command access is too wide |
| 8. Performance | Weak over time | Cost grows with every month of history |
| 9. Tests | Good core, weak edges | 603 tests pass; UI and startup are uncovered |
| 10. Dependencies | Good | 0 known vulnerabilities; license notices missing |
| 11. UI | Fair | Tokens mostly respected; focus, contrast and keyboard gaps |
| 12. Docs and tooling | Good | Thorough, with some stale parts |

### How to read the findings

- **Severity:** *high* = hurts users or blocks the plan; *medium* = will cost time or cause bugs; *low* = tidy up when nearby.
- **Fix size:** *S* = up to half a day, *M* = one to three days, *L* = more. These are estimates.
- **Paths** are shortened: `core/` = `tracker-core/src/` (split into `crates/` in R.11), `shell/` = `app/src-tauri/src/`, `ui/` = `app/src/`, `ext/` = `browser-extension/`.
- **"By reading"** means the finding follows from the code and was not reproduced.

What was not checked is listed [at the end](#not-checked).

---

## 1. Size and complexity

Clippy was run with pedantic lints and lowered thresholds, ESLint with complexity limits and `sonarjs`; no configuration was changed. At Clippy's default limits only one function is reported: `run`, which is too long.

| Largest files | Lines without tests | Test lines |
|---|---|---|
| `core/collector/mod.rs` | 999 | 2,711 |
| `shell/commands.rs` | 956 | 460 |
| `shell/overlay.rs` | 689 | 107 |
| `core/model.rs` | 665 | 228 |
| `core/overlay/settings.rs` | 635 | 314 |
| `ui/App.css` | 1,243 | – |
| `ui/settings/OverlayPage.tsx` | 461 | 0 |
| `ext/lib.js` | 432 | 627, shared with the other scripts |

| ID | Where | What is wrong | Why it matters | Severity | Size |
|---|---|---|---|---|---|
| S1 | `ui/settings/OverlayPage.tsx:71` | One component of 377 lines, complexity 16 | Each new overlay option makes it longer; it can't be tested in parts | Medium | M |
| S2 | `ui/settings/TrackingPage.tsx:153`, `:44`; `ui/dashboard/DayStrip.tsx:57`; `ui/shell/StatusBox.tsx:21` | Components of 164, 104, 144 and 132 lines mixing loading, state and markup | Same | Medium | M |
| S3 | `ui/dashboard/strip.ts:88` `smoothBars` | Complexity 20, cognitive 29: the most complex function in the repo. Also quadratic (P6) | Hard to change safely | Medium | S |
| S4 | `shell/lib.rs:122` `run` | 111 lines: the whole startup order in one function | Order matters, but nothing tests it (T2) | Medium | S |
| S5 | `core/stats/detail.rs:47` (100 lines), `core/overlay/view.rs:193` (94), `core/collector/live.rs:240` (78) | Long functions that mix several steps: querying, adding live time, shaping the result | Stats changes tend to touch them | Medium | M |
| S6 | `core/collector/browser.rs:188`, `core/browser/pipe_server.rs:105`, `core/overlay/place.rs:285` | Nine, nine and eight levels of nesting | Branches are easy to misread | Low | S |
| S7 | `core/runtime.rs:395` (complexity 16), `core/platform/windows/sampler.rs:130` (12), `core/collector/mod.rs:337` (12) | The message loop, sampler tick and heartbeat step each grow with every feature | These are the places where toggles would pile up | Medium | M |
| S8 | `shell/commands.rs:620` (7 arguments), `:602` and `:821` (6), `core/runtime.rs:356` (6), `core/collector/live.rs:330` (6) | Long parameter lists; 14 more functions have five | Several pass the same group (`conn`, time zone, range) each time | Low | S |
| S9 | `quality/baseline.json`, entries `S9` | Functions over the new limits that are not named above, such as `serve`, `wnd_proc`, `withLive`, `useDashboardStats`, `crateTexts` | Same as S1–S5, less far over | Low | M |
| S10 | Entries `S10` | Blocks nested one or two levels too deep, mostly in the Win32 sources and collector | As S6 | Low | M |
| S11 | Entries `S11` | Files over the size limit without a finding of their own, such as `model.rs`, `shell/overlay.rs`, `ext/lib.js`, and three components with 9–11 props | They do several jobs | Medium | L |

## 2. Clean code

`jscpd` found 14 Rust clones (108 lines, 0.49 %), mostly in test helpers, and 0.2–0.5 % in TypeScript and JavaScript.

| ID | Where | What is wrong | Why it matters | Severity | Size |
|---|---|---|---|---|---|
| C1 | `shell/tray.rs:273`, `core/stats/today.rs:47`, `core/overlay/view.rs:210`, `ui/dashboard/live.ts:181` | "Used today" (stored + live) is computed four times, once in TypeScript | Four places must agree; a new rule about what counts needs four edits | Medium | M |
| C2 | `shell/live.rs`, `shell/overlay.rs:103`, `shell/commands.rs`; `STATE_LABELS` in `ui/dashboard/live.ts:266`, `ui/dashboard/DayStrip.tsx:34`, `ui/overlay/Overlay.tsx:31` | State names and labels are mapped repeatedly. Many DTOs mirror a core struct field by field, and the TypeScript types are a third copy | A new field needs three or four edits, and nothing checks that Rust and TypeScript agree (T3) | Medium | M |
| C3 | `core/stats/live.rs:138` `Block3`, `core/stats/top.rs:11` `Block` | Two enums for the same three blocks | Extra conversions and an unclear name | Low | S |
| C4 | `core/stats/live.rs:365` ↔ `ui/dashboard/top.ts:21` | Rows are matched by a string key (`"site:" + domain`) built separately in Rust and TypeScript | A change on one side silently breaks the highlight and live time | Medium | S |
| C5 | `core/model.rs:223`, `core/collector/browser.rs:37`, `core/browser/registration.rs:50`, migration 002 | Browsers are listed in four places | Adding one needs three of them. Migration 002 must stay as it is | Medium | S |
| C6 | `core/db/settings.rs`, `core/overlay/settings.rs:609`, `:643`, `core/db/backup.rs:169` | The SQL that writes a setting appears eight times, and the "invalid value, use default" block seven times | See A5 | Low | S |
| C7 | `core/stats/blocks.rs:43`, `core/stats/detail.rs:67` and others | Summing time by state is repeated in at least six types | Adding a state or a filter touches all | Low | S |
| C8 | `shell/live.rs:32`, `shell/tray.rs:36`, `shell/browser.rs:27` | The snapshot helper and its 500 ms timeout exist three times | The lock problem in R4 must be fixed three times | Low | S |
| C9 | `ui/format.ts`, `ext/lib.js`, `shell/tray.rs:391` | Three duration formatters. Two are hard to avoid: the extension can't import from the app | Texts can drift | Low | S |
| C10 | `ui/dashboard/DetailedList.tsx:144` ↔ `:303`; `ui/format.ts:34` ↔ `:56` | Small real copies: two list renderers, and the rounding that makes parts add up | A fix can miss one copy | Low | S |
| C11 | `core/overlay/place.rs:87` ↔ `ui/overlay/overlay.css` | Widget sizes are numbers in Rust that must match the CSS by hand | A style change can cut off a widget, with no failing test | Medium | M |
| C12 | `live_overlay_with(pages: bool)` (`core/stats/live.rs:398`); `games` in `BlockCard` (`ui/dashboard/Dashboard.tsx:251`); `siteOnly`, `mini`, `thin`; `sendActiveTab(onlyChanges)` in `ext/background.js` | Flag arguments. `games` repeats what `block` already says | Calls are hard to read | Low | S |
| C13 | `ext/lib.js:93` `onFocusAction` | Returns two different answers that `background.js` treats the same | Suggests a difference that doesn't exist | Low | S |
| C14 | `core/model.rs` (`duration_ms`), `core/collector/mod.rs` (`open_segment`, `is_paused`), `core/overlay/place.rs` (`PANEL_MIN_WIDTH`), `core/platform/windows/registry.rs` (`delete_key`) | Public items not used outside tests. `knip` also lists 16 TypeScript exports and 8 types used only in their own file or tests | Noise; `pub` hides dead code from the compiler | Low | S |
| C15 | `core/stats/live.rs:129` `Apps` | Named for apps but also looks up sites | Misleading name | Low | S |
| C16 | Entries `C16` | Nested conditional expressions, and small Clippy findings | Harder to read than needed | Low | S |
| C17 | Entries `C17` | Five copies of 6–13 lines not named above, such as the range query in `core/stats/strip.rs` and `summary.rs` | A fix can miss one copy | Low | S |

No comment was found that contradicts its code. SPEC text that does is in area 6.

## 3. Design principles

| ID | Where | What is wrong | Why it matters | Severity | Size |
|---|---|---|---|---|---|
| D1 | `core/collector/mod.rs:186` | `Collector` merges, batches, caches ids, and handles pending time, away, gaps, clock jumps, pause, browser tabs, background layers, sessions and the live snapshot. 27 fields, about 40 methods | Phase 6 (privacy) and phase 7 (categories) both land here, and optional features can't be cut out | High | L |
| D2 | `core/collector/mod.rs:337`, `:408`; `core/collector/live.rs` | The collector calls browser, background, microphone and video logic directly, and `live.rs` reads its private fields | Adding or disabling a signal means editing the main algorithm | High | L |
| D3 | `core/platform/windows/sampler.rs:30` | `Win32HeartbeatSource` owns the window, audio, background and gamepad sources as concrete fields; `Heartbeat` has one field per signal | A new source changes the struct, the sampler and the tests that build a `Heartbeat` | Medium | M |
| D4 | `core/collector/mod.rs:88`, `:114` | The `SegmentStore` trait and its SQLite implementation sit in the collector | The abstraction exists, but the collector still depends on SQLite | Low | S |
| D5 | `core/stats/top.rs:25`, `core/stats/detail.rs`, `core/stats/live.rs`, `core/overlay/view.rs` | Which block an app belongs to is a SQL text fragment in some places and a separate lookup in others | Privacy and category filters will have to join in each of them | Medium | M |
| D6 | `core/browser/protocol.rs` (`QuickAdd`, `GetAliases`, `Aliases`, `genre`, `private_mode`); alias branches in stats; `addr_hash` and `category_id` columns | Built ahead for phases 6 and 7, unused today | Fine for the schema. The rest must be kept working without anyone using it | Low | S |

**Where a pattern would help**

- A common interface for signal sources and passive rules (D2, D3): several already exist and more are planned.
- One description per setting: key, type, default, limits, how it is applied (A5).
- One "stored + live" totals function (C1).

**Where it would not**

- Traits for the database, the hub or the Tauri shell. Each has one implementation, and tests already use in-memory SQLite.
- A state management library or a router in the UI. Two screens and one polling hook don't need them.
- An event bus between threads. The single collector channel is simple and gives a clear order.
- Separate migrations per feature. One linear list is easier to upgrade from any older release.

## 4. Architecture

| ID | Where | What is wrong | Why it matters | Severity | Size |
|---|---|---|---|---|---|
| A1 | `shell/lib.rs:122–219`, `core/platform/windows/sampler.rs:30`, `ui/App.tsx`, `ui/dashboard/Dashboard.tsx` | The code has no notion of a feature: services start unconditionally, commands are one static list, screens are fixed | Blocks the goal of features that can be switched off | High | L |
| A2 | `core/runtime.rs` ⇄ `core/platform/windows/{events,sampler}.rs` | Cyclic dependency: the runtime creates the sources, which use types from the runtime | Neither can be moved or replaced alone | Medium | S |
| A3 | `core/stats/live.rs`, `core/overlay/view.rs` → `core/collector` | Statistics and overlay depend on the collector for the snapshot types | Collector changes reach into every view | Medium | M |
| A4 | `core/overlay/{settings,place,view}.rs`, `shell/overlay.rs`, `ui/overlay/*`, `ui/settings/OverlayPage.tsx` | One new overlay widget means edits in about ten places | 7.12 adds a fourth widget | Medium | M |
| A5 | `core/db/settings.rs`, `core/overlay/settings.rs`, `shell/commands.rs:855–935`, `core/runtime.rs:218`, `:271` | A setting needs a key, getter, setter, command, DTO, TypeScript type and form. It then takes effect by message, by a 10 s re-read, or only after a restart (`url.query_allowlist`) | Every feature toggle will be a setting | Medium | M |
| A6 | `core/stats/*`, `core/collector/*` → `core/browser/{url,psl}` | Site and address logic lives in the browser integration, but stats need it even when the integration is off | Old site data must stay readable | Medium | S |
| A7 | `shell/commands.rs` | 15 commands with DTOs, conversion and range logic for stats, settings and apps in one file | Grows with each phase; features can't own their commands | Medium | M |
| A8 | `ui/settings/*` | Each page repeats loading, saving and error handling; checkbox rows are written out about eight times | Slow to extend, small differences in behavior | Medium | M |

### Features as modules

The goal is that each feature can be switched off in Settings while windows, input, AFK states and the database always run. This is what stands in the way today. The last column is a suggestion for step 2, not a decision.

| Feature | Started unconditionally | Called directly by the core | UI that assumes it | Schema, settings, extension | Old data when off |
|---|---|---|---|---|---|
| **Browser integration** | Pipe thread and host registration in HKCU at every start (`shell/browser.rs:111`); no off switch | `Collector.browsers`, `sample_key`, `front_tab`; `psl` and `url` in stats and overlay | Extension card, site rows, "No site data", site line in the overlay | `sites`, `urls`, `titles`; `popup.show_seconds`, `url.query_allowlist`. The extension would show "not running", and the registry keys would stay | Keep and show. New browser time has no site |
| **Overlay** | Closest to the goal: with `overlay.enabled` off there is no window or hotkey. The plugin, its state and the emitter check remain | `sessions` in `Collector` is always tracked | Its Settings section is always listed | `overlay.*` keys | Nothing stored; keep its settings |
| **Passive: sound, microphone** | Audio is sampled every 2 s inside the tick | `process_heartbeat` and `sample_key` read both; `PassiveReason` bits | Passive in every chart; a passive rule per app | `passive_reason`, `passive_policy`. There are per-app rules but no global switch | Keep as `passive`. New idle time becomes AFK |
| **Passive: video** | The content script runs in every http(s) page | `browsers.video_playing` | As above | Needs the browser integration. The app can't tell the extension to stop watching | As above |
| **Passive: fullscreen** | Checked every tick | `sample_key` | As above | As for sound | As above |
| **Gamepad** | Polled every tick, with a slow re-probe of empty slots | `Heartbeat::input_ms` takes the latest of keyboard, mouse and gamepad | None | None. The easiest to switch off | Nothing stored |
| **Background layers** | Sampled with audio every 2 s | `record_background`, two `BgLayer` fields, `flush` | `BackgroundCard` hides at zero, but its query always runs | `layer` check in migration 001. Needs audio, and the browser integration for tabs | Keep; show it for past days |
| **Privacy** (phase 6) | No code yet | Must run before storage, so inside `sample_key` and the live snapshot | Disabled menu item, popup button | Tables and columns exist | Switching off must never reveal hidden names |
| **Categories** (phase 7) | No code yet | Category set at write time | Disabled menu item | Tables and columns exist | Keep; hide |
| **Reports** (phase 7) | No code yet | None: only reads | Disabled menu item | None | Nothing stored |

A switch must also respect two dependencies: video and background tabs need the browser integration, and background layers need audio.

Linear, global migrations are not a blocker: the tables of a disabled feature can stay unused.

### What would block plugins later

Noted only; nothing is designed here.

- **No registries.** Sources, passive rules, AFK thresholds and statistics are called by name, so nothing can be added or replaced at runtime.
- **Closed enums.** State, layer, block, kind and widget are Rust enums, partly repeated in SQL `CHECK` constraints and TypeScript unions.
- **No stable data interface.** Stats return types made for one screen; there is no general query a plugin could use.
- **Fixed command list.** `generate_handler!` is static, and every window can call every command (Z1).
- **Fixed dashboard layout.** Cards are placed in JSX, share one hook that loads everything, and are styled by one global `App.css`.
- **Hand-written settings UI.** Nothing is generated from a description.
- **One theme.** The tokens are a good base, but there is one dark set, about 40 raw font sizes and two copies of the token file.
- **CSP.** It has no `wasm-unsafe-eval`, so WASM could run in Rust but not in the WebView.

## 5. Rust

**In good shape:** no `unwrap` and one `expect` (startup) outside tests. All 105 `unsafe` blocks are in 13 files under `platform/windows/`, each with a `SAFETY` comment. The collector runs without locks.

| ID | Where | What is wrong | Why it matters | Severity | Size |
|---|---|---|---|---|---|
| R1 | `shell/lib.rs:162` | An error from `start_tracker` goes to Tauri, which panics. Release builds have no console and abort on panic, so the app vanishes. A damaged database and a downgrade (`SchemaTooNew`) both lead here. By reading | The user can't know what happened. A failed backup does show a message box (`:100`) | High | S |
| R2 | `Cargo.toml` (`panic = "abort"`), `core/runtime.rs:337` | SPEC §10 wants a crashed source to restart after 5 s. There is no `catch_unwind` or panic hook, and the "thread panicked" branch can't run in release. Task 7.9 plans the restart | One panic in any source ends tracking, without a log line | Medium | M |
| R3 | `core/collector/mod.rs:210` | `unwritten` grows without limit while writes fail; SPEC says at most 10 minutes | Memory grows while the disk is full, slowly | Low | S |
| R4 | `shell/live.rs:309`, `shell/tray.rs:249`, `shell/browser.rs:30` | The `runtime` mutex is held while waiting up to 500 ms for a snapshot | Pause, resume and other snapshots wait, partly on the main thread | Medium | S |
| R5 | `core/collector/mod.rs:771` `resolve_pending` | Pending time is taken out before the flush and the rewrite. If either fails, that time stays `active`. By reading | Wrong active time after a write error at that moment. Rare | Medium | S |
| R6 | `core/db/backup.rs:131`, `:156` | If an *old* backup can't be deleted, the whole backup step fails and the app refuses to start. By reading | One locked old file blocks the start after an upgrade | Medium | S |
| R7 | `core/platform/windows/pipe.rs:180`, `core/browser/hub.rs` | Pipe writes wait without a timeout | A host that stops reading blocks its thread, or a broadcast to all | Low | M |
| R8 | `core/db/backup.rs` | File errors are wrapped as `Error::Invariant` | Misleading text in the log and message box | Low | S |
| R9 | `shell/tray.rs:340–384`, `core/platform/windows/process.rs:188`, `registry.rs:85`, `pipe.rs:183`, `core/browser/psl.rs:136`, `protocol.rs:46` | 14 places index slices directly | No wrong one was found, but a mistake would end the app (R2) | Low | S |
| R10 | `Cargo.toml:7` | `rust-version = "1.85"` is wrong: the code uses `if … && let`, which needs 1.88, and a locked crate needs 1.89 | A dry run of `cargo update` proposed many *downgrades* to fit 1.85 | Medium | S |
| R11 | `tracker-engine`, `collector/live.rs` (`Held::queued`) | Found in R.12, older than it. The live snapshot takes every closed segment that waits for the next write as `main` time, also those of the background layers. Tried: 3 s of a finished song were 3 s of used time too much; in the recorded days up to 18 s | After a change of the background source, the live totals are too high until the next write, at most 10 s. Nothing wrong is stored | Low | S |

**Work per tick:** the exe name, path and window title are new strings each second. Audio sessions are listed every 2 s and processes every 10 s. An unchanged browser tab costs two comparisons. None of this needs changing for speed.

## 6. Our own rules

**These hold:**

- None of the 112 log calls writes a title, URL or rule pattern.
- There are no network calls in the app, host or extension. The CSP allows only the app itself and Tauri's IPC.
- TypeScript is strict and has no `any`. Schema changes are numbered migrations.

| ID | Where | What is wrong | Why it matters | Severity | Size |
|---|---|---|---|---|---|
| O1 | `core/collector/browser.rs:316` | If an incognito window comes to the front and the extension's message hasn't arrived yet, or another profile's older tab is the latest report, the result is `NoData` and the raw window title is stored. By reading; it follows SPEC §7.4 | An incognito page title can reach the database, probably for a second or so | High (raised by the owner: privacy is the core promise) | M |
| O2 | SPEC §10 (lines 810–811) | Restart after a panic and the 10-minute buffer limit are not built (R2, R3) | SPEC is the source of truth | Medium | S |
| O3 | SPEC §10 (line 817), `app/src-tauri/capabilities/` | SPEC says capabilities are limited to the app's own commands. Both windows have `core:default`, and app commands are not restricted (Z1) | Same | Medium | S |
| O4 | SPEC §1 (line 39) | Describes one separate write connection; the code opens a new one per write (P4) | Same | Low | S |
| O5 | SPEC §9.9 (lines 745, 765) | Says `stats_background` has no `until_ms` (it has), and lists `settings_set(key, value)` (it doesn't exist) | Same | Low | S |
| O6 | SPEC §5 (line 400), §1.1 | The settings list lacks `dashboard.show_seconds`. The layout lacks `collector/background.rs`, `stats/detail.rs`, `stats/today.rs` and others, and shows the future `privacy/` and `categories/` as present | Same | Low | S |
| O7 | `core/platform/windows/sampler.rs:130`, `core/collector/mod.rs:496` | Exe names are logged. SPEC allows it today | Phase 6 must not log a hidden app's name | Low | S |
| O8 | `docs/RELEASE.md` | "Shareable release": 0.5.0 was not started on a fresh account, on Windows 10 or with SmartScreen (your decision), and license texts are missing (L1) | Must be settled before a release is shared | Medium | M |

## 7. Security

**In good shape:**

- The pipe admits only the current user (`D:P(A;;GA;;;<user sid>)`), rejects remote clients and refuses a second owner of its name.
- Frames are capped at 1 MiB and versions are checked. Browser names are cleaned before display.
- Command inputs such as ranges, limits and settings are validated.
- No shell or file plugin is exposed to the UI.

| ID | Where | What is wrong | Why it matters | Severity | Size |
|---|---|---|---|---|---|
| Z1 | `app/src-tauri/build.rs`, `app/src-tauri/capabilities/overlay.json` | There is no command manifest, so the overlay window may call all 29 commands, including settings and pause | Harmless while all content is ours. It matters for PIN-locked data (6.4) and for plugins | Medium | S |
| Z2 | `core/browser/protocol.rs:112` | Titles and URLs have no length limit of their own, only the 1 MiB frame | A page with a huge title could be stored in full | Low | S |
| Z3 | `core/browser/pipe_server.rs:71` | No limit on connections; each one gets a thread | A faulty local program could create many | Low | S |
| Z4 | `core/browser/pipe_server.rs` | Any program of the same user can connect and report false tabs | Accepted in the threat model; listed for completeness | Low | – |
| Z5 | `ext/manifest.json` | Access to all http(s) pages and a script in every frame | Needed for video detection and explained in SPEC §4.2.1. It can't be turned off with the feature | Low | M |

## 8. Performance

The database numbers come from a **synthetic** database measured with Python's SQLite 3.50: 3,200 segments a day for 365 days (1.17 million rows, 155 MB). Your real row count per day was not checked, and the cost grows in proportion to it.

| Query for one day | Now | With a lower bound on the start time |
|---|---|---|
| Summary | 83.5 ms | 1.0 ms |
| Blocks | 85 ms | 2.0 ms |
| Sites | 81 ms | 1.6 ms |
| Detail | 89 ms | 3.2 ms |
| Strip | 89 ms | 3.0 ms |
| Cutting a range (AFK rewrite) | 85 ms | 8.9 ms |

| Synthetic history | Queries per overlay second | Queries per dashboard refresh |
|---|---|---|
| 90 days, 3,200 rows a day | 77 ms | 92 ms |
| 365 days, 1,200 rows a day | 109 ms | 115 ms |
| 365 days, 3,200 rows a day | 304 ms | 350 ms |

| ID | Where | What is wrong | Why it matters | Severity | Size |
|---|---|---|---|---|---|
| P1 | `core/stats/mod.rs:33`, `core/stats/strip.rs:55`, `core/stats/summary.rs:74`, `core/db/repo.rs:390` | The filter is `end_ms > from AND start_ms < to`, but the index covers only `start_ms`. SQLite therefore reads every older row, as `EXPLAIN` confirms | Slower every month. With the overlay shown, about a third of one core after the synthetic year. A lower bound needs a known longest segment, and `away` can last days | High | M |
| P2 | `shell/commands.rs`, `live.rs`, `browser.rs`, `overlay.rs`, `tracking.rs`, `autostart.rs` | All 29 commands are sync functions, which Tauri runs on the main thread. They include stats, opening the database, registry reads every 2 s on the Tracking page, and copying the host exe | Tray, windows and overlay freeze for as long | High | M |
| P3 | `shell/lib.rs:28`, `shell/live.rs:329` | There is one read connection behind one mutex, and the emitter holds it during all its queries each second | Dashboard queries can't overlap, and the main thread waits for the emitter. Makes P1 and P2 worse | Medium | M |
| P4 | `shell/commands.rs:865–924`, `shell/overlay.rs:338`, `core/db/schema.rs:29`; `ui/settings/OverlayPage.tsx:291`, `:252`, `ui/settings/TrackingPage.tsx:137` | Each settings write opens the database, checks migrations and re-detects app kinds. The opacity slider and some number fields save on every step | Repeated for each step of a drag, on the main thread | Medium | S |
| P5 | `core/overlay/view.rs:193–273` | The overlay recomputes stored totals every second, although they change only about every 10 s | Makes P1 up to ten times more expensive | High | M |
| P6 | `ui/dashboard/strip.ts:88` | `smoothBars` is quadratic: 2.4 ms for 200 bars, 13.5 ms for 1,000, 205 ms for 4,000. Live bars make it run again each second | A day with very many switches makes the dashboard stutter | Medium | S |
| P7 | `ui/dashboard/Dashboard.tsx:36`, `ui/dashboard/useDashboardStats.ts:112` | The whole dashboard re-renders each second, without `memo`. Each expanded row runs its own query at every refresh | Adds to P2; not measured | Low | M |
| P8 | `core/db/migrations/001_initial.sql:79` | `seg_start` may be redundant next to `seg_layer_start` | Extra work per write and a larger file. Needs checking first | Low | S |
| P9 | `docs/PERF.md` | Last measured in phase 3: app 6–7 MB, with overlay 78 MB, with dashboard 152 MB including WebView2. Phases 4 and 5 were never measured | The budgets (50 MB, near-zero CPU) are unproven for 0.5.0 | Medium | S |

## 9. Tests

| Suite | Result | Time |
|---|---|---|
| `cargo test --workspace` | 440 passed, 0 failed, 6 ignored (they need a desktop) | 7–8 s for `tracker-core`, nearly all of it one property test (7.3 s) |
| `pnpm test` | 163 passed in 22 files | 0.8 s |

The `tracker-core` suite was run six more times without a failure.

| ID | Where | What is wrong | Why it matters | Severity | Size |
|---|---|---|---|---|---|
| T1 | `ui/**/*.tsx`, `ui/dashboard/useDashboardStats.ts` | No component or hook test; only helper functions are covered | Polling and stale-data logic is untested, and the refactor will change these files | Medium | M |
| T2 | `shell/lib.rs`, `shell/browser.rs` | No tests for startup, its failure paths, browser registration or status | Problems like R1 stay unnoticed | Medium | M |
| T3 | DTOs in `shell/*` ↔ `ui/api/*` | Nothing checks that both sides match | A renamed field fails only at runtime | Medium | S |
| T4 | `core/stats/*`, `core/db/*` | No test uses a large history | Problems like P1 stay unnoticed | Medium | S |
| T5 | `core/runtime.rs:538`, `:579`, `:603`, `:628`; `core/platform/windows/events.rs:530`, `pipe.rs:383`; `core/browser/pipe_server.rs:185`; `native-host/tests/relay.rs:143` | Tests wait in real time | They may fail on a busy PC | Low | S |
| T6 | `core/logging.rs:217` | The privacy test searches the source for the words "title" and "url" | It misses a title logged under another name. Task 6.3 plans a real check | Low | S |
| T7 | `core/collector/mod.rs` | 2,711 lines of tests sit in the same file and can reach private state | They protect the refactor, but splitting the file will force some to change | Low | M |

## 10. Dependencies and licenses

- **Vulnerabilities:** none known. `cargo audit` checked 503 crates and gave 7 warnings; `pnpm audit` found nothing.
- **Unused:** `knip` found no unused npm package or file. No tool was run for unused crates.

| ID | Where | What is wrong | Why it matters | Severity | Size |
|---|---|---|---|---|---|
| L1 | Repository root, installer | No third-party notices, no license for the app itself, no README. The app ships code under MIT, Apache-2.0, BSD, Unicode-3.0 and MPL-2.0 (5 crates), and two OFL fonts | Most of these licenses require their text or a notice to go with the program. This should be fixed before sharing a release. It is not legal advice | High | S |
| L2 | `Cargo.toml` (`chrono` 0.4.45) | Reported as unmaintained (RUSTSEC-2026-0543). A direct dependency, used for all day ranges | No urgent risk, but fixes are unlikely | Medium | M |
| L3 | `Cargo.lock` (`serde`, `serde_core`, `serde_derive` 1.0.229) | The locked versions were withdrawn ("yanked") | They should be updated | Low | S |
| L4 | `app/package.json` | Small updates for Inter, ESLint and Node types; TypeScript 7 is a major version | Nothing urgent | Low | S |
| L5 | `app` fonts | Greek, Cyrillic and Vietnamese subsets are bundled | Titles in those scripts may need them; otherwise they only add size | Low | S |

The other three `cargo audit` warnings (`zbus_names`, `zvariant`, `zvariant_derive`) are not in the Windows build. Duplicate crate versions are all indirect.

## 11. UI

**In good shape:** CSS colors come from tokens. Two badge colors are set in the extension's scripts (`ext/lib.js:347`, `ext/background.js:72`). Normal and muted text has a contrast of 5.4:1 or better.

| ID | Where | What is wrong | Why it matters | Severity | Size |
|---|---|---|---|---|---|
| U1 | `ext/popup.css`, `ui/overlay/overlay.css` | No focus style of their own; the app has one (`ui/App.css:21`) | Keyboard users get only the browser default in the popup | Low | S |
| U2 | `ui/shell/StatusBox.tsx:136` | The pause menu declares `role="menu"` but has no arrow keys and doesn't move the focus | Screen readers announce a menu that doesn't act like one | Medium | S |
| U3 | `ui/dashboard/DayStrip.tsx:57` | Details of the day strip appear on mouse hover only | Not reachable by keyboard | Medium | M |
| U4 | `ui/styles/tokens.css` | Low contrast: "away" 1.7:1 and "desktop" 2.9:1 against the card (3:1 expected); faint and accent text 4.4:1 on raised surfaces (4.5:1 expected) | "Away" is hard to see in the strip | Medium | S |
| U5 | `ui/App.css:92`, `ext/popup.html:27` | Disabled menu items and the "coming in 0.6" button have 1.7–2.3:1. The version number is hard-coded | Allowed for disabled items, but hard to read; the text can become wrong | Low | S |
| U6 | `ui/App.css`, `ui/overlay/overlay.css`, `ext/popup.css` | More than 40 raw font sizes, from 9 to 44 px; DESIGN.md lists sizes only in prose | Themes and scaling can't change them | Medium | M |
| U7 | `ui/App.css:339`, `:346`, `ui/site/site.css:32` | Raw radii of 7, 3 and 4 px | Against the token rule in CLAUDE.md | Low | S |
| U8 | `ui/App.css` | 1,243 lines of global CSS for all screens | Features and widgets can't own their styles | Medium | M |
| U9 | `ext/tokens.css` | Full copy of the app's tokens, kept equal by a test | Accepted: the extension has no build step | Low | – |

## 12. Docs and tooling

| ID | Where | What is wrong | Why it matters | Severity | Size |
|---|---|---|---|---|---|
| X1 | `REVIEW.md` | Instructions from after task 3.4 that still read as current ("Read this whole file, then…") | Misleads a new reader or session | Low | S |
| X2 | `docs/TASKS.md:4` | The handoff note is dated 2026-12-11 and its "done this session" list is from phase 4 | Same | Low | S |
| X3 | Six files (listed in `app/scripts/check-release.mjs`) | The version is set by hand in each; the release check catches a mismatch | Small repeated effort | Low | S |
| X4 | Repository | No single script runs all checks, and there is no CI | A step can be forgotten | Medium | S |
| X5 | `docs/RELEASE.md:166` | The antivirus check is described but not done, and there is no user README | Planned in P.4 of TASKS; needed before sharing | Medium | S |
| X6 | `docs/SPEC.md` | 838 lines, many very long, holding behavior, history of decisions and API lists together | Makes drift like O4–O6 easy to miss | Low | M |

---

## Where each finding goes

Added in R.9 (2026-12-12). Every finding is fixed, has a task in [`TASKS.md`](TASKS.md), or is marked "won't fix" with a reason. The tasks for entries of `quality/baseline.json` are named in the tasks themselves.

| Finding | Where |
|---|---|
| S1 | R.17.3 |
| S2 | R.17.2, R.17.3, R.17.4 |
| S3 | R.17.4 |
| S4 | R.16.3 |
| S5 | R.12.6, R.14.2, R.14.3 |
| S6 | R.12.5, R.15.4, R.18.2 |
| S7 | R.12.5, R.12.6, R.15.3 |
| S8 | R.10.1, R.12.6, R.14.2, R.14.3, R.16.1, R.16.2, R.17.2, R.17.4 |
| S9 | R.12.5, R.14.2, R.14.3, R.15.3, R.15.4, R.16.3, R.17.3, R.17.5, R.17.7, R.18.1, R.18.2, R.19.1 |
| S10 | R.15.4 |
| S11 | R.11.1, R.11.2, R.12.6, R.13.1, R.14.3, R.16.3, R.17.2, R.17.5, R.17.7, R.18.1 |
| C1 | R.14.3 |
| C2 | R.2.2 (types); the rest R.16.2 |
| C3, C7, C15 | R.14.2 |
| C4 | R.16.2 |
| C5 | Fixed in R.11.1 |
| C6 | Fixed in R.13.1 |
| C8 | R.14.1 |
| C9 | **Won't fix.** The tray, the app and the extension run in three places that can't share code. Each formatter is small and tested |
| C10 | R.17.5 |
| C11 | R.18.2 |
| C12 | R.14.3, R.17.5, R.17.7 |
| C13 | R.17.7 |
| C14 | Unused exports in TypeScript: R.16.2, R.17.4, R.17.5, R.18.2. Rust: `duration_ms` done in R.11.1, the collector's R.12.6, `PANEL_MIN_WIDTH` R.18.2; `delete_key` gets its use in R.15.5 |
| C16 | R.12.1, R.12.6, R.14.3, R.16.3, R.17.3, R.17.4, R.17.7, R.18.1, R.18.2 |
| C17 | R.14.1, R.14.2, R.14.3, R.17.3 |
| D1 | Fixed in R.12.1–R.12.6 |
| D2 | Fixed in R.12.5 |
| D3 | R.15.3 |
| D4 | Fixed in R.11.2 |
| D5 | R.14.2 |
| D6 | The parts get their use: aliases and quick add in 6.2–6.6, genre in 7.10, categories in 7.1 |
| A1 | R.15.2, R.15.3, R.15.5, R.15.6, R.17.2 (R.15.7 dropped in 6.0: privacy is always on) |
| A2, A3 | Fixed in R.11.1–R.11.4, the last of it (engine → browser, signals) in R.12.5 |
| A4 | R.18.1, R.18.2 |
| A5 | Fixed in R.13.1, R.13.2 |
| A6 | Fixed in R.11.1 |
| A7 | R.16.1 |
| A8 | R.17.3 |
| R1, R6, R10 | Fixed in R.0 |
| R2 | The log in R.0.5; the restart in 7.9 |
| R3 | 7.9 |
| R4 | R.14.1 |
| R5 | Fixed in R.12.3 |
| R11 | Fixed in R.12.7 |
| R7 | R.15.4 |
| R8 | Fixed in R.11.2 |
| R9 | R.15.4, R.16.3, R.19.1 |
| O1 | Fixed in R.0.2 |
| O2 | 7.9; the spec marks both as planned since R.11.5 |
| O3 | R.14.4 |
| O4 | Fixed in R.13.2: the code does what the spec says |
| O5, O6 | Fixed in R.11.5 |
| O7 | 6.3 |
| O8 | Licenses fixed in R.0.8; a fresh PC, Windows 10 and SmartScreen in P.4 |
| Z1 | R.14.4 |
| Z2, Z3 | R.15.4 |
| Z4 | **Won't fix.** A program of the same user can do much more than send false tabs; the threat model accepts it |
| Z5 | R.15.5: with video off the script stops watching. The access to all pages itself stays: video detection needs it, and Chrome asks for it at installation |
| P1, P5 | Fixed in R.0.6 and R.0.7; old days in R.14.2 |
| P2 | New ones stopped in R.2.3; the old ones R.13.2, R.14.1 |
| P3 | R.14.1 |
| P4 | One open connection: fixed in R.13.2. Saving at every step: R.17.3 |
| P6 | R.17.4 |
| P7 | R.17.5 |
| P8 | R.14.2 |
| P9 | R.15.1 |
| T1 | R.17.1 |
| T2 | R.15.5, R.16.3 |
| T3 | R.2.2 (types); the rest R.16.2 |
| T4 | Fixed in R.10.3 |
| T5 | Fixed in R.10.4 |
| T6 | All crates since R.11.2; 6.3 |
| T7 | Fixed in R.10.1 |
| L1, L3 | Fixed in R.0 |
| L2, L4 | R.19.2 |
| L5 | **Won't fix.** Window titles can be in these scripts, and the fonts cost little |
| U1 | R.17.7, R.17.8 |
| U2, U3, U4 | R.17.8 |
| U5 | 6.6 (the fixed version number), R.17.8 |
| U6 | R.17.6, R.17.7, R.18.2 |
| U7, U8 | R.17.6 |
| U9 | **Won't fix.** The extension has no build step, and a test keeps the copy equal |
| X1, X6 | Fixed in R.11.5 |
| X2 | Fixed in R.0.9 |
| X3 | Fixed in R.11.4: one place for Rust. The three JSON files stay, as each tool reads its own; the release check compares them |
| X4 | Fixed in R.2 |
| X5 | P.4 |

## Not checked

- **Your production data.** It was not opened. Real row counts and query times may be better or worse than the synthetic ones.
- **Memory and CPU of 0.5.0**, including WebView2. The figures in P9 are from phase 3.
- **The running app.** R1, R5, R6 and O1 come from reading the code. The UI was not tested with a screen reader or by keyboard only.
- **Outdated and unused Rust crates.** Only the security check and a dry-run update were done.
- **Windows 10, a fresh account, SmartScreen and antivirus**, as already noted for 0.5.0.
- **A few small files** were covered by the tools but not read closely: some Win32 wrappers (`registry`, `dialog`, `instance`, `idle`, `gamepad`), `psl.rs`, `devtools`, and parts of the popup and overlay CSS.
