
# Tasks

> **Handoff (2026-12-31).**
> - **Now:** phases 6 and 7 are done; 0.7.0 is released (tag `v0.7.0`), pushed and installed on prod (Dec 31). 0.8.0 is built and tagged (`v0.8.0`, Dec 31), pushed; VirusTotal: 2 of 69, one of them Microsoft (`docs/RELEASE.md`); left as it is (owner). Checked on the laptop (P.4.5); its fixes are 0.8.1 (`v0.8.1`), pushed and on prod (Jan 1). The short check of 0.8.1 on the laptop (`docs/CLEAN-PC.md`) is skipped for now (owner, Jan 1): maybe later. What the owner found on prod (P.4.10) is 0.8.2 (`v0.8.2`, pushed Jan 1, not on prod yet). Next: phase 8. The points from "Where we are" on are from Dec 25.
> - **Order of Polish (owner, Dec 31; replaces the order of the numbers):** P.8 (done) → P.6 (done: genres removed) → P.7 (done) → P.1 (done) → P.5 (done) → P.3 (done) → P.2 (done) → P.4 (last, but before the app is given to anyone). P.1, P.5, P.3 and P.2 change the look: designed first (`pnpm design`), built after the owner approves it. New features are tested on dev; prod stays on 0.7.0 until the owner trusts it.
> - **Where we are:** phases 1–5 are done; 0.5.0 is released (tag `v0.5.0`). The refactor (R.0–R.19) is done. Nothing after 0.4.1 is pushed.
> - **Next:** step 5 is done (R.15.1–R.15.6: measurements, module table and host, signal bits, a pipe that can stop, Browser and Video, Background layers). Step 6 (R.16.1–R.16.3) is done; step 7 (R.17.1–R.17.8) is done and checked by the owner (Dec 23); step 8 (R.18.1–R.18.2) is done, with fixes after the owner's first look (Move frame, heights from Rust); the owner will check the widget order himself; R.19 and D.2 are done; 0.5.2 is released (tag `v0.5.2`, installed and checked by the owner, Dec 23). T.1.1–T.1.3 are done (test plan, coverage, edge cases). The owner ran the checklist (Dec 24): A10 (gamepad), D6 (4:00, after the day start hour can be set) and G2 are left; its findings are fixed in F.1.6–F.1.9, released in 0.5.3 and 0.5.4 and checked. T.1 is done (long run, Dec 24). F.1 (with F.1.14 and F.1.15) and F.2 are done (Dec 25; F.2 stays on TypeScript 6, blocked), checked by the owner on dev, not released or pushed (prod is 0.5.4). The design sessions (7.0, 6.0, DS.1) are done. DS.2 (the new look, both designs) is done (Dec 25), checked by the owner on dev, not released. Phase 6 is done and released as 0.6.0 (6.7, Dec 26, tag `v0.6.0`, not pushed). **Next:** the owner installs 0.6.0 on prod and checks it (`docs/RELEASE.md`, 0.6.0 results); then phase 7, only when the owner asks. 0.5.5 only when the owner asks. After the coming steps prod is updated only once the new build has been tried on dev. The full `pnpm perf run` was done after the install: nothing slower (`docs/PERF.md`). The Overlay is a module in the table but keeps its own switch (`overlay.enabled`): it is not on the Modules page.
> - **Dev** (Dec 19): its database was restored with `pnpm db:copy-prod` (F.1.3); dev starts. Step 5 of the refactor can use it. The owner's other findings from testing 0.5.1 are F.1.1–F.1.2 and F.1.4, the state filter in 7.5, P.5 and two ideas in `docs/IDEAS.md`.
> - **Refactor:** steps 1–4 are done (R.10–R.14: crates, the Collector in parts, one settings table, reading) and 0.5.1 is cut (R.14.5), not pushed. The owner has used it on prod for about a week (Dec 22). Dev next to prod for a few hours was not done for 0.5.1 and moves to the end of the refactor, before 0.5.2 is installed (owner, Dec 22; R.19.4).
> - **Order (owner, Dec 19; replaces Dec 13):** F.1.3 (dev starts again) → DS.1 (done) → steps 5–8 and loose ends (R.15–R.19; the refactor keeps the looks, the new design is not mixed in), with F.1.2 any time before 0.5.2 (done) and F.1.1 and F.1.4 after R.17.5 → guide against the final code (D.2) → release 0.5.2 → testing (T.1) → the other fixes (F.1) → the new look (DS.2; place confirmed by the owner, Dec 22) → phase 6 → phase 7 → polish → MVP. Phases 6 and 7 build their screens from the DS.1 mockups. The sections of this file keep their old places.
> - **Owner decisions after R.3:** option C (eight crates); privacy off leaves existing rules working; Sound and Microphone are two switches. Details: `docs/ARCHITECTURE.md` §10.
> - **Owner decisions after R.1:** O1 (incognito title) was high. Old data of a switched-off feature is kept and shown, the feature writes nothing new, and switching privacy off never reveals hidden names.
> - **Since 0.5.1** the database has migration 003 (an index): 0.5.0 can't open it any more.
> - **Open manual checks (owner):** on prod, the 0.4.1 → 0.5.0 upgrade and the passive cap (5.10); before a release is shared, a fresh account, Windows 10, SmartScreen and antivirus (P.4).

Work **one task at a time**, in order. After each task, run the build, tests and lint (see `CLAUDE.md`) and tick the box. Section numbers (§) refer to the spec; `docs/SPEC.md` says which file holds which.

Each phase ends with a **manual check** that a person can do by hand.

---

## Phase 1: Window + idle tracker → SQLite, minimal output

- [x] **1.1 Tooling baseline.** Add `rustfmt.toml` and workspace lints (`clippy::all`, `unsafe_op_in_unsafe_fn`). Replace the template `add()` in `tracker-core`. Add `tracing` and `thiserror`.
  *Done when:* `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass on a clean tree.
- [x] **1.2 Core model.** `model.rs`: `Heartbeat`, `WindowInfo`, `State`, `Layer`, `Segment`, `SampleKey`; `Clock` trait with `SystemClock` and `FakeClock`.
  *Done when:* types compile, and a `FakeClock` test advances time deterministically.
- [x] **1.3 DB schema + migrations.** `db/schema.rs`: connection setup pragmas (§5), `user_version` migrations, migration 001 with the full §5 schema; dictionary upserts (`apps`, `titles`, `sites`, `urls`).
  *Done when:* a test opens an in-memory DB, migrates, and re-running the migrations is a no-op; upserting the same exe twice returns the same id.
- [x] **1.4 Foreground window source.** `platform/windows/window.rs` + `process.rs`: foreground hwnd, title, pid, exe name/path (cached by pid + creation time), minimized/shell → `None`, UWP host resolution.
  *Done when:* an `#[ignore]` smoke test prints the current foreground window, and unit tests cover the pid-reuse cache logic.
- [x] **1.5 Idle source.** `idle.rs`: `GetLastInputInfo` → wall-clock `last_input_ms`, with 32-bit tick wrap handled.
  *Done when:* unit tests for the tick→wall conversion (including wrap) pass.
- [x] **1.6 Sampler + naive writer.** `runtime.rs`: 1 Hz drift-corrected sampler thread → collector thread that merges by (app, title) with the §3.2 rule and writes segments (state = `active` if idle < 180 s, else `afk`; no retroactivity yet).
  *Done when:* merge tests (§4.4 cases 1–3, without the away part) pass.
- [x] **1.7 Minimal output.** Wire the runtime into the Tauri app (`lib.rs`), with the DB in `app_local_data_dir`. Replace the template `greet` page with a plain table "today: app, title, duration" refreshed every 5 s. Remove the temporary `[workspace.lints.cargo] unused_dependencies = "allow"` from the root `Cargo.toml`.
  *Done when:* **manual check:** run `pnpm tauri dev`, switch between 3 apps for a few minutes, and the table shows them with plausible durations; `sqlite3 tracker.db "select count(*) from segments"` grows.

## Phase 2: Segment merging and active / AFK / away states

- [x] **2.1 Pending buffer + retroactive AFK.** `collector/pending.rs` and `state.rs` per §4.3 (no passive signals yet, policy treated as `none`), with a writer-side trim/split transaction for the retroactive rewrite.
  *Done when:* §4.4 cases 4, 8 and 9 pass.
- [x] **2.2 System events.** `events.rs`: hidden message-only window on its own thread; lock/unlock, suspend/resume, console disconnect, end session → `SystemEvent`s; the collector produces `away` segments with reasons, and shutdown flushes synchronously.
  *Done when:* cases 10 and 11 pass with fake events; **manual check:** lock the PC (Win+L) for 1 min, unlock, and the DB shows an `away/lock` segment of ~60 s.
- [x] **2.3 Gap and clock handling.** §2.3: gaps > 3 s split segments, > 60 s without an event → `away/unknown`, wall/monotonic divergence → fresh segment.
  *Done when:* cases 3 (away part) and 12 pass.
- [x] **2.4 Batched persistence.** The open segment is updated at most every 10 s; flushes are batched in one transaction; flush on shutdown.
  *Done when:* a test with a fake clock counts ≤ 1 write transaction per 10 s in steady state; killing the process loses ≤ 10 s (checked manually once).
- [x] **2.5 Overlap invariant property test.** `proptest` that generates random heartbeat/event sequences and asserts that no `main` segments overlap and that every `end ≥ start` (case 15).
  *Done when:* it runs 1,000 cases green.
- [x] **2.6 Phase output.** The minimal page shows the state column and today's totals per state.
  *Done when:* **manual check:** leave the PC idle for 4 min, and the last ~4 min become AFK, including the 3 min before the threshold fired.
- [x] **2.7 Physical input only.** §2.2.1: Raw Input (keyboard + mouse, `RIDEV_INPUTSINK`) on the system-events window as the idle source; only input with a device handle counts. `GetLastInputInfo` as fallback (registration failure, lost registration found by a 10 s check) and as a "synthetic input detected" diagnostic with the exe name. Jitter fix: keep the previous wall time while `dwTime` is unchanged. Tao's device event filter set to `Always`.
  *Done when:* unit tests for the jitter fix and the synthetic-input detector pass; an `#[ignore]` smoke test receives physical input; **manual check:** idle 4 min in Aion 2 (which injects input every ~50 s) and the last ~4 min become AFK; typing in an elevated window (e.g. an admin terminal) keeps the state `active`.
- [x] **2.8 Log file.** §10 logging: `tracing-subscriber` in the app writing to a size-rotated `logs/tracker.log` (5 × 2 MB) in the app data dir, info level, plus stderr in debug builds; a source-scan test that no `tracing` call mentions titles or URLs.
  *Done when:* rotation tests (cap, file count, oldest dropped, append on reopen) and the scan test pass; **manual check:** after `pnpm tauri dev`, `logs/tracker.log` in the app data dir shows "tracking started" and "raw input registered", and contains no window titles.
- [x] **2.9 Synthetic input diagnostics.** §2.2.1 diagnostics: count injected Raw Input events and unmatched `GetLastInputInfo` input per foreground exe, logged once a minute when non-zero; `Heartbeat::last_synthetic_ms` and a log line when time turns AFK with synthetic input in the last minute. Log timestamps in local time with offset (§10).
  *Done when:* tests for the per-minute aggregation and the AFK log condition pass; **manual check:** a day of normal use, then the log is reviewed for injected/unmatched input outside games.
  *Result (2026-12-10):* the log covers Dec 9 01:22 – Dec 10 18:21, about 6 h of tracked time over several sessions. Aion 2 injects about one mouse event a minute (180 injected over 150 logged minutes); it is filtered, as intended. Injected input outside games (claude.exe, rustrover64.exe, chrome.exe, the tracker itself: 1–2 a minute) appears only while Aion 2 was running in the background (Dec 9 01:22–03:15); events are attributed to the foreground exe, not their source, so this is Aion's injector, not those apps. `unmatched` stays at 0–2 a minute and never exceeds `injected` much, so no physical input is being missed. Two "turned AFK with recent synthetic input" lines (Dec 9 02:38 chrome.exe, 02:49 claude.exe) fall in the same Aion period; they are correct if the owner was away then. No real problem found.
- [x] **2.10 Elevated foreground windows** (review after 3.4). Unknown whether Raw Input reaches the (non-elevated) tracker while an elevated window is in front; if not, that time wrongly turns AFK. **Step 1, manual check (owner):** run `pnpm tauri dev` normally (not as admin); open *Terminal (Admin)* via Win+X; type in it steadily for 4 min without touching other windows; then (a) the dashboard shows the terminal as active, not AFK, and (b) `logs/tracker.log` has no `synthetic input in the last minute exe=windowsterminal.exe` lines with large `unmatched=` counts (`unmatched` = input Windows saw that Raw Input did not deliver). **Step 2, only if the check fails:** detect an elevated foreground process (token elevation, cached per pid like exe info); while one is in front, use `GetLastInputInfo` as the idle source and log once per switch "elevated foreground: using GetLastInputInfo" with the exe name.
  *Done when:* the step-1 result is recorded here. If step 2 was needed: unit tests for the source selection (elevated → fallback, back to Raw Input after it loses focus), and the step-1 check passes.
  *Result (2026-12-10):* step 1 cannot be tested on the owner's PC: UAC is off (`EnableLUA = 0`), so `explorer.exe` and every process the owner starts, the tracker included, run elevated. A non-elevated tracker in front of an elevated window cannot occur there. Three attempts were made; each time the tracker ran elevated. Step 2 was added as a safeguard anyway (SPEC §2.2.1): elevation is cached per process with the exe info, and a non-elevated tracker uses `GetLastInputInfo` while an elevated window is in front. Unit tests cover the source selection (elevated → fallback, back to Raw Input after it loses focus, one log per switch, an elevated tracker never switches) and the elevation cache. If UAC is turned on later, rerun step 1 (with the safeguard, the check is that the terminal shows as active and the log has the `elevated foreground: using GetLastInputInfo` line).
- [x] **2.11 Clock jump after a system event** (review after 3.4). A backward wall-clock jump after a system event (e.g. resume) but before the next heartbeat is not detected (§2.3). First confirm whether Rust's monotonic clock (`Instant`, QPC on Windows) keeps counting during sleep, then decide the fix and update §2.3.
  *Done when:* the sleep behavior is confirmed (a documented `#[ignore]` test or a manual sleep/resume run with logged deltas) and written into §2.3; if a fix is needed, a `FakeClock` test with event → `jump_wall` → heartbeat shows no overlap and no `end < start`.
  *Result:* Microsoft documents that QPC (Rust's `Instant` on Windows) counts sleep and hibernate, so a jump after resume was already caught; Rust leaves it unspecified, so the clock check now also measures from the latest system event (tests: resume, unlock and lock followed by a backward jump, and a monotonic clock that skipped the sleep). The collector logs `resumed from sleep` with `wall_ms` and `mono_ms`. **Manual check (2026-12-09, passed):** S3 sleep of ~3.5 min logged `resumed from sleep wall_ms=207927 mono_ms=207941` (14 ms apart), so `Instant` counts sleep on this machine; the DB shows one `away/sleep` segment 03:21:12–03:24:40 and no clock-jump line.

## Phase 3: Dashboard (top apps, compact mode), tray, autostart

- [x] **3.1 Frontend tooling.** Add ESLint (typescript-eslint, react-hooks), Prettier, Vitest; `pnpm lint`, `pnpm test`, `pnpm typecheck` scripts; CSP per §10.
  *Done when:* all three scripts pass in `app/`.
- [x] **3.2 Stats queries v1.** `stats/`: day ranges with `day_start_hour` (§5.2), clipping, `stats_summary` (used/active/passive/afk totals), `stats_top(block=apps)`. Tests use an in-memory DB with fixture segments, including midnight-crossing segments.
  *Done when:* query tests pass, including clipping at day boundaries.
- [x] **3.3 Typed command layer.** `commands.rs` + `app/src/api/` wrappers with shared error type; app kinds (`browser` exe list).
  *Done when:* the UI calls `stats_summary` and `stats_top` with type-checked results.
- [x] **3.4 App shell + Compact dashboard.** Nav, range picker (Day/Week/Month), Compact blocks (Browser, Games, Apps by app kind), active/passive/AFK bar, duration formatter (with Vitest tests). The detail-level switch is present but only Compact is enabled.
  *Done when:* **manual check:** the dashboard shows today's real numbers matching the phase-1 table; ◀ ▶ navigates days.
- [x] **3.4.1 Game detection and kind override** (review after 3.4). `AppKind::detect`: a built-in game exe list (incl. `aion2.exe`) and game library folders (Steam, Epic, GOG, EA, Ubisoft, Riot, Xbox; launchers excluded), applied on first record, on path change and on every DB open for automatic `app` kinds; `set_app_kind` storage and the `app_set_kind` command (`null` = back to automatic).
  *Done when:* detection tests (library paths, launchers excluded, browser list wins), refresh tests (manual and non-`app` kinds kept) and override/reset tests pass; **manual check:** after a restart, the dashboard shows Aion 2 time under Games.
- [x] **3.4.2 Desktop time apart** (review after 3.4). `main` time with no app, alias or private flag is no longer used/tracked time or in the Apps block / top list; `stats_summary` reports `desktop_ms`, shown next to Away.
  *Done when:* summary, block and top tests show desktop time only in `desktop_ms`; private and alias time without an app still count.
- [x] **3.4.3 Day start hint** (review after 3.4). `settings_get` returns `day_start_hour`; the top bar shows "Day starts at 04:00" under the date (hidden for midnight).
  *Done when:* command and formatter tests pass; **manual check:** between 00:00 and 04:00 the picker shows the previous date with the hint under it.
- [x] **3.4.4 Design system** (review after 3.4). Tokens from the review in `app/src/styles/tokens.css`, documented in `docs/DESIGN.md`; Inter and Space Grotesk bundled locally (`@fontsource-variable`); shell and Compact dashboard restyled to the mockups (sidebar with icons, header with title/date, summary card, block cards).
  *Done when:* typecheck, lint and tests pass (header text tests); the build has no remote URLs; **manual check:** `pnpm tauri dev` looks like `docs/design/design-compact.html` minus the parts listed under "Not built yet" in DESIGN.md.
- [x] **3.4.5 Non-game tools in library folders** (owner decision after the 3.4 review). `NON_GAME_DIRS` / `NON_GAME_EXES` in `model.rs`: launchers, Steam-installed tools (Wallpaper Engine, SteamVR, Soundpad, Lossless Scaling, Blender, fpsVR, OVR Advanced Settings, Steamworks Shared) and `_CommonRedist` stay `app`; the refresh on DB open turns automatic `game` kinds of such tools back into `app`.
  *Done when:* detection tests (tools by folder and by exe name stay apps; games beside them stay games) and refresh tests (automatic `game` → `app`, manual `game` kept) pass.
- [x] **3.5 Day strip.** ECharts custom series: one strip per day, colored by state for now.
  *Done when:* the strip shows AFK and away gaps at correct positions for a fixture day (snapshot of computed bars) and with real data.
- [x] **3.5.2 Day strip review fixes** (owner check of 3.5 with real data, Dec 8). (1) No ECharts tooltip: it lived inside the clipped strip and could show as an empty dark box; the strip gets its own tooltip outside the strip. (2) One definition of **used time** = active + passive + AFK (away and desktop excluded): the summary total, its percentages, block totals and top entries all use it; `tracked`/`open` fields go, blocks and top entries report `active`/`passive`/`afk`/`used`. (3) The Games big number shows played (active) time, labelled "played" (owner's choice for now). (4) Display-only smoothing: same-state bars with gaps under 60 s merge, small gaps close, bars under 1 min are absorbed into a neighbour; the tooltip still shows the exact bar. (5) A 40 px strip; hovering anywhere on it shows the nearest bar (or the no-data stretch). (6) "No data" (tracker not running) is hatched and in the legend; the future part of today stays plain.
  *Done when:* tests that summary parts (Rust and UI) sum to used time and the percentages to 100; block/top tests with the new fields; smoothing tests (merge, gap closing, absorption, exact bars kept) and hover tests (inside a bar, snap to a near bar, no-data stretch); **manual check:** Dec 8 shows no empty box, Used = Active + Passive + AFK, Games reads "played", the strip reads at a glance, hovering anywhere gives a tooltip, and no-data stretches are hatched.
- [x] **3.5.3 Strip tooltip placement** (owner check of 3.5.2). The strip tooltip goes below the strip when there is no room above it (it covered the legend), measured against the legend and the window top.
  *Done when:* placement tests (legend too close → below, room → above, window top); **manual check:** hovering the day strip no longer covers the legend.
- [x] **3.5.1 Live UI updates** (review after 3.4). DB writes stay every 10 s. While the window is open, the core emits a small event every second with the open segment and the pending buffer (app or alias or "Private time", state, duration so far), privacy-filtered like the tray sample; no events while the window is closed. The UI adds it on top of the DB stats without a full re-query per second, and shows the "Now" bar from the mockup. Tentative time during idle shows as "pending" (greyed, e.g. "last 40 s pending · no input") so the retroactive AFK rewrite does not look like a bug.
  *Done when:* tests for the event payload (privacy filtering, pending vs settled time) and for merging live time into the displayed totals (no double counting after the next DB flush); **manual check:** the "Now" bar ticks every second, the totals grow without jumps at each 10 s flush, idle time shows as pending and then becomes AFK, and no events are sent with the window closed (log or debug counter).
- [x] **3.5.4 Live seconds on Today** (owner request after 3.5.1). On today's day view the used time, its active/passive/AFK (and pending) parts with percentages, and the block numbers show seconds and tick with the live event; only the block that owns the current app moves. The Now bar shows seconds. Past days, weeks and months show minutes. Shown parts are rounded (largest remainder) so they add up to the shown used time.
  *Done when:* a collector test checks at every second that used = active + passive + AFK + pending = the sum of the blocks, that nothing is counted twice or lost and that used never jumps more than the elapsed second, across flushes, the AFK switch, a lock and switches RustRover → Chrome → Aion; UI tests for seconds formatting, unit rounding and blocks summing to used; **manual check:** on Today the used time ticks every second and only the current app's block moves.
- [x] **3.5.5 SPEC consistency pass** (owner request after 3.5.1; docs only). §4.3: synthetic input no longer counts (points to §2.2.1 and its limits, 7.11); §3.1: desktop time is not used time (§8); §9.1: the light theme is P.2; §3.2: the UI adds live time to the 10 s old stored data; §2.2.1: the synthetic-input setting is task 7.11; §2.3: untracked gaps show as "No data"; §1.1: collector files `away.rs`, `live.rs`.
  *Done when:* SPEC has no statement contradicting a later task's decision found in a full scan.
- [x] **3.5.6 Token usage review** (owner request after 3.5.1). Evaluated Graphify and Context7: neither installed (see the commit message). CLAUDE.md gets short end-of-task reports and token-saving reading rules.
  *Done when:* CLAUDE.md stays under ~80 lines.
- [x] **3.6 Tray + window lifecycle.** Tray icon/menu (Open, Pause submenu, Resume, Quit). Close destroys the WebView; single-instance plugin; tooltip with today's used time. (Single instance is per flavour once 3.9 adds the dev identifier; the plugin keys its lock on the identifier, so no change here.)
  *Done when:* **manual check:** close the window, and Task Manager shows no WebView2 processes for the app; the app process is < 50 MB; the tray "Open" brings the window back; a second launch focuses the existing one.
- [x] **3.6.1 Plan local prod and distribution** (owner request after 3.6; docs only). SPEC §0 (flavours, single instance per flavour, distribution), §7.1 (host name, pipe and extension ID per flavour; one host maps the caller origin to its pipe), §10 (autostart prod only) and new §10.1 (flavours, release, DB backup before upgrade, copy prod → dev, distribution to others); tasks 3.9 and P.4 added, 3.8 and 4.2–4.4 updated.
  *Done when:* SPEC and TASKS describe both plans with no contradiction to existing sections.
- [x] **3.7 Pause.** `tracking_pause/resume`, `paused_until_ms`, the status pill (the sidebar status box of the mockup, §9.1) and tray icon state.
  *Done when:* pausing 15 min stops new segments and resumes automatically (test with a fake clock + manual check).
- [x] **3.7.1 Review fixes after 3.7** (owner check of 3.7). (1) The sidebar pause button is a split button: click = 15 min, a menu with 30 min / 1 h / until resumed. (2) App names: the exe's FileDescription is read (it never was) and fills `apps.display_name` while unset, so the Now bar shows "Activity Tracker", not "activity-tracker.exe". (3) Summary legend: time and % stay on one line; when narrow, whole entries wrap alike.
  *Done when:* tests for the description (process cache, cleaning, a Win32 read of `explorer.exe`, display name set once and an override kept) and the pause lengths; **manual check:** the split button pauses 30 min / 1 h / until resumed, the Now bar names apps by their description, Active's % stays next to its time.
- [x] **3.7.2 Plan release order and the in-game overlay** (owner decisions after 3.7; docs only). 3.9 before 3.8; a release task 3.10 for 0.3.0 (the first prod install); the overlay as 3.11 with SPEC §9.10; the Game Bar widget as 8.10.
  *Done when:* SPEC and TASKS describe the order and the overlay with no contradiction to existing sections.
- [x] **3.9 Local prod build** (owner request after 3.6; §0, §10.1; built **before 3.8**, owner decision after 3.7, so autostart is built on the prod flavour). Prod and dev flavours: `tauri.dev.conf.json` (identifier `com.activitytracker.app.dev`, "Activity Tracker DEV" title), `pnpm tauri dev` always uses it; flavour read from the identifier; "DEV" in the tray tooltip and a dev tray icon; a debug build with the prod identifier refuses to start. DB backup before migration / version change (online backup, keep 5, failure stops the start). `pnpm db:copy-prod`. NSIS installer config with desktop shortcut; `CHANGELOG.md`; `docs/RELEASE.md` with the release, backup-restore and update steps. The version stays `0.1.0` here: 0.3.0 is cut in 3.10, and no prod build is handed over before it.
  *Done when:* tests for the flavour mapping (identifier → names, pipe, host name), the backup decision (version or migration differs → backup; same → none), backup rotation (keep 5) and failure handling; `pnpm tauri build` produces the installer (built, not installed); **manual check (dev only):** `pnpm tauri dev` shows "DEV" in the title and tooltip with its own tray icon and its own data dir, a second dev launch focuses it, and `pnpm db:copy-prod` fills the dev DB from the existing prod data.
- [x] **3.8 Autostart.** `tauri-plugin-autostart` with `--minimized`, toggle in Settings. **Prod flavour only** (§10): dev never registers it and hides the toggle.
  *Done when:* tests that dev never registers autostart and that `--minimized` starts without a window; the sign-out/sign-in check is part of the 0.3.0 install check (3.10).
- [x] **3.10 Release 0.3.0** (owner decision after 3.7: the daily prod install, with everything from phase 3). Version `0.3.0` in all manifests, `CHANGELOG.md` entry, tag `v0.3.0`, installer per `docs/RELEASE.md`.
  *Done when:* **manual check** on the owner's PC: the installer adds a desktop shortcut; the installed app shows the data collected so far (the existing data dir is prod) and leaves a backup in `backups\`; it runs side by side with `pnpm tauri dev`, and a second launch of each focuses its own window; with autostart enabled, after a sign-out/sign-in it runs in the tray without a window; closing the window leaves no WebView2 processes and the app process is < 50 MB; pause, tray and tooltip work.
- [x] **3.10.1 Big numbers never wrap inside** (owner check of 0.3.0). In a narrow window the Apps number wrapped as "1 h 47 min 47" + "s". `formatDuration` joins each number and unit with a no-break space; the summary and block numbers shrink with their card (container units).
  *Done when:* a format test that pairs are joined by no-break spaces; **manual check (dev):** narrow the window with a live time over an hour: the numbers shrink and never split a pair. Ships to prod with the next release.
- [x] **3.10.2 Overlay becomes general** (owner change after 0.3.0; docs only). SPEC §9.10 and task 3.11: an overlay over any window, not only games; enable switch, configurable hotkey with a conflict warning, corner presets and Move mode, toggleable items, auto-hide "only over games" default off. Settings keys (§4) and the Settings screen (§9.7) updated.
  *Done when:* SPEC and TASKS describe the general overlay with no contradiction to existing sections.
- [x] **3.11 Overlay v1** (owner request after 3.7, changed after 0.3.0 from an in-game overlay to a general one; §9.10; before phase 4). A small transparent, always-on-top, click-through window over any app that never takes focus. Items, each toggleable: the app in front (or alias / Private time) and the time on it; today's used, active and AFK; with a game in front, its played / AFK today. Enable switch in Settings (off = no hotkey registered); configurable global hotkey (default `Ctrl+Shift+O`) with a warning when another app holds it; corner presets plus Move mode (drag anywhere, saved per monitor, clamped to the screen); opacity; optional auto-hide "only over games" (default off). Never injects into any process; exclusive fullscreen not supported in v1 (documented). No WebView while hidden.
  *Done when:* tests for the overlay view model (app / alias / Private time / Desktop / Away in front, time on the app, today's used / active / AFK, game in front or not, items toggled off) and the settings (defaults, validation, hotkey parsing, custom position clamped to the monitor or moved to the primary one); RAM with the overlay shown and hidden recorded in `docs/PERF.md` (hidden: no extra WebView2 process); **manual check:** over a normal app and over a borderless-windowed game the overlay shows the right items and clicks pass through; Move mode drags it and the position is kept after a restart; changing the hotkey applies at once and a held hotkey shows the warning; the enable switch off removes the overlay and frees the hotkey; opacity and auto-hide "only over games" apply.
- [x] **3.11.1 Overlay budget decision** (owner decision after the 3.11 check; docs only). SPEC §0 and §9.10: the 50 MB budget is for the app with the dashboard and the overlay closed; the WebView overlay is kept (opt-in, nothing while hidden, cost documented); a native Win32 window stays a fallback idea. Release-build measurement added to `docs/PERF.md`.
  *Done when:* SPEC and PERF.md agree; **manual check (owner):** the release overlay measured over a ~30 min borderless game session, recorded in PERF.md.
- [x] **3.12 Modular overlay + Settings sections** (owner request after 3.11; §9.7, §9.10; mockup `docs/design/design-overlay.html`). Settings gets sub-sections in a left list (General · Overlay · Tracking · Data), one page each; the overlay settings move to Overlay. The overlay is made of widgets, any combination on: **A Mini pill** (one line: app, session time, AFK), **B Card** (session time big, today's state bar, today used / AFK, a game line with a game in front; since 3.12.1 the "App today" line for every app), **C Blocks** (Browser / Games / Apps today with bars, as in Compact); item checkboxes per widget. Layout **Combined** (enabled widgets stacked in one panel, order chosen in Settings, moved together) or **Separate** (each widget its own panel; Move mode drags each one; positions saved per widget and monitor). Window architecture: separate Tauri windows (one WebView each) vs one full-screen transparent click-through window holding all panels (one WebView; must not hurt games or input): measured, one picked, reasons in §9.10 and `docs/PERF.md`.
  *Done when:* tests for the widget view models (A, B, C; items off; game in front or not; privacy), the settings (defaults, migration of the 3.11 keys, validation, widget order, per-widget positions clamped / moved to the primary monitor); both architectures measured (RAM, CPU, input/game impact) in PERF.md; **manual check:** Settings sub-sections; each widget alone and combined over a normal app and a borderless game; Combined order and one Move; Separate with each widget dragged and kept after a restart; clicks pass through everywhere except in Move mode.
- [x] **3.12.1 Overlay session rule + "App today" line** (owner request during phase 4; §9.10, §5). 1) Session rule as a setting in Settings → Overlay: "Restart on switch" (any other app restarts the session) or "Keep for N min" (default, N = 5, 1–30, validated): the per-app session continues if the same app comes back within N min, restarts only after a longer break or after Away; Desktop counts as another app; AFK never restarts it; A → B → A within N continues A's session. 2) "App today" line for every app, not only games: "<app> · today <used> · AFK <afk>"; games keep "played … · AFK …"; one item checkbox (`app_today`) in the Card replacing "Game line", the 3.11/3.12 migrations keep working; aliases / Private time as usual; browsers add the current site from 4.6.1 ("youtube.com · today 46 min").
  *Done when:* collector tests for both modes, the N boundary, A → B → A, Away and Desktop; view-model tests (app, game, browser, alias, private); settings tests (defaults, validation, migration of `game`); **manual check:** switch away for 2 min and back: the overlay session continues; for 6 min: it restarts; Chrome shows the site line.
- [x] **3.12.2 SPEC / TASKS consistency pass** (owner request with 3.12.1, docs only). 1) TASKS.md: 7.11 has lost its "Done when" (the osk.exe check is now under 7.12): move it back so each task has its own. 2) §9.10, §9.7 (Settings → Overlay), §5 settings keys, §9.9 commands and the task texts (3.11, 3.12, 3.12.1, 4.6.1, 7.12, P.3) all describe the same behaviour. 3) Then scan the whole SPEC and TASKS for any other statement that contradicts a later decision, an outdated name, a broken cross-reference (§ numbers, task numbers) or a task with a missing or misplaced "Done when". Fix what is found and list it in a few lines in the report.
  *Done when:* the fixes are listed in the commit message and the report.
  *Result:* 7.11 has its "Done when" back (it sat under 7.12); §9.10 Card item `game` → `app_today` and the Session bullet now follow the 3.12.1 session rule; §9.7 and the §9.10 Settings bullet list the session rule; §5 notes the legacy `overlay.items` key; §1.1 layout lists the files that exist now (overlay/, logging.rs, url.rs, psl.rs, overlay.rs, browser.rs, autostart.rs, PERF.md, UI folders); 3.12's text points to the 3.12.1 line; a stale note under 7.12 removed. Cross-references (§ and task numbers) checked by script: none broken.
- [x] **3.13 Release 0.3.1** (owner request after the 3.12 check). Version `0.3.1` in all manifests, `CHANGELOG.md` entry (overlay widgets, Settings sections, the big-number fix from 3.10.1), tag `v0.3.1`, installer per `docs/RELEASE.md`.
  *Done when:* **manual check** on the owner's PC: installing over 0.3.0 keeps the data and leaves a `tracker-0.3.0-…` backup in `backups\`; Settings shows the sections and Data says 0.3.1; the overlay (off by default) can be turned on in prod and works as in dev; autostart still starts it in the tray.

## Phase 4: Browser extension (active tab) via Native Messaging

- [x] **4.0 Ask: Firefox support?** (review after 3.4). The plan registers only Chromium browsers. Before starting phase 4, ask the owner whether Firefox is needed; if yes, update §7 (manifest location, `allowed_extensions` instead of `allowed_origins`, MV2/MV3 differences) and the phase 4 tasks first.
  *Done when:* the owner's answer is recorded here and §7 matches it.
  **Answer (owner, Dec 11):** no Firefox for now, Chromium browsers only (§0, §7.1). Firefox support is a later task (8.11). The protocol and the native host stay browser-neutral (no Chrome-only fields or assumptions beyond the origin argument), so adding Firefox needs no rework. Phase 4 mockups: `docs/design/design-p4-dashboard.html`, `design-p4-popup.html`, `design-p4-settings.html` (only the parts marked "NEW" change; numbers, sites and the extension ID are placeholders).

- [x] **4.1 Protocol types.** `browser/protocol.rs`: serde types for all §7.3 messages and a length-prefixed framing codec (read/write, 1 MB cap).
  *Done when:* round-trip tests for every message and the framing tests (partial reads, oversize rejection) pass.
- [x] **4.2 native-host crate.** Add `native-host` to the workspace: stdio ⇄ pipe relay, retry every 5 s, exit on stdin EOF. One binary for both flavours: it maps the caller origin (first argument) to the prod or dev pipe and exits on an unknown origin (§7.1).
  *Done when:* an integration test with an in-process pipe server relays frames both ways; the release binary is < 1 MB.
- [x] **4.3 Pipe server + registration.** Named pipe with a current-user-only DACL; the app writes the host manifest and HKCU registry keys for all Chromium browsers on startup (idempotent). Pipe name, host name and manifest location per flavour (§7.1).
  *Done when:* after app start, `reg query` shows the keys and the manifest path exists; a test client can connect and receives `hello_ack`.
- [x] **4.4 Extension MV3.** `manifest.json` (fixed `key`, `tabs` + `nativeMessaging`, `incognito: not_allowed`), service worker: connect, `hello`, `tab`/`focus_none`/`keepalive`/`resync` handling, reconnect with backoff. Prod and dev keys (two IDs); `pnpm ext:dev` writes the gitignored `browser-extension-dev/` copy with the dev key, "DEV" name and dev host name in `flavour.js` (§7.1).
  *Done when:* **manual check:** load it unpacked in Chrome; the host process appears; switching tabs produces `tab` messages (seen in a debug log of message types only).
- [x] **4.5 URL normalization + tab attribution.** §5.1 normalization (with tests), §7.4 matching of tab to window, `url_id`/`site_id` on browser segments, "no extension data" fallback. Every page and video is stored as its own URL and tab title (`url_id`, `title_id`) on the segment, so the history for the detailed views (4.9, 7.5) is there from the start.
  *Done when:* unit tests for normalization (query allowlist, www, fragments) and attribution (title match, stale data) pass; **manual check:** switching between YouTube and GitHub tabs produces separate segments with domains.
- [x] **4.5.1 Per-item URL parameters** (review after 3.4). Check that §5.1 normalization keeps the parameters that identify one item, so each item is its own entry in Detailed mode: YouTube `v` (also on `m.youtube.com`, `youtu.be/<id>` and `/shorts/<id>`), and similar keys on other sites the owner uses (collect them from a day of real URLs, counts only). Extend the §5.1 allowlist where needed.
  *Done when:* normalization tests show two YouTube videos give two URLs and tracking parameters (`t`, `si`, `utm_*`, `feature`) are dropped; a collector test shows switching between two videos in one tab stores two segments with different `url_id`s; §5.1 lists the final allowlist.
- [x] **4.6 Top sites.** `stats_top(block=browser)` grouped by eTLD+1 (embedded PSL subset); the Browser block shows the top 4 sites with bars and "+ N more" (mockup `design-p4-dashboard.html`).
  *Done when:* query tests pass, and the dashboard shows the top sites today.
- [x] **4.6.1 Site in the Now bar and overlay** (owner request at the start of phase 4; mockup `design-p4-dashboard.html`). With a browser in front, the live label carries the site: the Now bar shows "app · site" (e.g. "Google Chrome · youtube.com"), and the overlay widgets show the site the same way. Privacy-filtered like the label (§9.9): domain only (eTLD+1), never titles or URLs; no site for alias, private or "no extension data" time.
  *Done when:* tests for the live label (site present with extension data, absent without it and for private time) and the overlay view model; **manual check:** the Now bar and the overlay show "Google Chrome · youtube.com" on YouTube.
- [x] **4.6.2 Site badges + no false Private time** (owner check after 4.7.2; §7.4, DESIGN.md). 1) Site badges in the domain's color (FNV-1a hash → `--site-1..10`, white text ≥ 4.5:1), the same in the Browser block, the overlay's site parts and the popup (its `lib.js` copy of the hash is kept equal by a test); Detailed lite (4.9) uses the same `SiteTile`. "Private time" gets a lock icon and "Browser pages" a browser-window icon; apps keep a grey initial. 2) 2 min of "Private time" on a day without incognito: a `focus_none` sent while Chrome was not focused (app restart, extension reconnect, popup before 4.7.1) stayed until the next tab event, because no focus event came when the owner went back to Chrome. The extension now checks the focus every 2 s and sends changes only; DevTools windows are reported as a browser page (`devtools://devtools`); a disconnect is "no extension data". Seconds in the site rows stay with 4.10.
  *Done when:* tests: badge colors (stable, in range, spread, popup copy equal), tiles per row kind; attribution (`focus_none` → private, then disconnect → no data, new instance without a tab → no data, `chrome://` and DevTools tabs → browser pages); extension focus report (no `focus_none` while a window or the popup is focused, DevTools as a tab, only changes sent). **Manual check:** the Browser block shows colored badges matching the popup and the overlay; reloading the extension on `chrome://extensions` and opening DevTools add no Private time.
- [x] **4.7 Popup + extension status.** Popup (mockup `design-p4-popup.html`): status (Tracking / Paused / App not running), the current site with its time today, today's used time; the "Hide this site" button is present but disabled until 0.6. Settings → Tracking (mockup `design-p4-settings.html`, §9.7): per-browser connection status, this flavour's extension ID, "Re-register native host", short install steps for Chrome, "Firefox not supported yet".
  *Done when:* **manual check:** the popup reflects pause state within 2 s; Settings → Tracking shows Chrome as connected while the extension runs.
- [x] **4.7.1 Fixes after the 4.7 check** (owner check of 4.4–4.7). 1) Overlay text was cut ("Google Chrome · y…", "… · AF…"): panels grow from 236 up to 300 px, the app name is cut first, then the site, never times; with a browser and the Card header on, the app-today line leaves out the repeated app name (§9.10). 2) The popup showed "No site" after a moment: opening it took the focus, the extension sent `focus_none` and the app recorded the time as private. Now the popup sends its own tab's URL with `get_status` and the app answers with that domain's time today; no `focus_none` while a popup is open, the tab is re-sent when it opens, and the app keeps the tab while the popup asks (§7.3, §7.4).
  *Done when:* tests: popup URL → site and time (stored + live, browser pages none), the hub passes the URL on, attribution keeps the tab while the popup is open and loses it 2.5 s after, `focus_none` still wins; extension focus rule and `get_status` message; overlay parts for long app and site names and the token / Rust width match. **Manual check:** the popup stays on "youtube.com · … today" while open, and the DB shows no private segment for that time; the overlay shows a long browser name with the site and the times uncut.
- [x] **4.7.2 Overlay clarity** (owner check of 4.7.1; §9.10, §7.5). 1) Explicit labels: "All apps · 32 min · AFK 0 s", "Chrome · 8 min · AFK 0 s" (games "… · played … · AFK …"), "youtube.com · 7 min"; app names drop a vendor prefix ("Google Chrome" → "Chrome"). 2) Combined shows the header / session and today's total once (first widget that has them); later widgets leave those rows out; Separate keeps every widget complete. 3) "Show seconds" for the overlay (Settings → Overlay, `overlay.show_seconds`) and for the popup (Settings → Tracking, `popup.show_seconds`), both default on.
  *Done when:* tests for the labels (total, app, game, alias, private, site, short names), Combined dedupe (orders, empty widget dropped, off widgets ignored, plan height) vs Separate (payload keeps the header), seconds on / off (overlay parts, payload flag, settings round trip, popup view); **manual check:** Combined with all three widgets shows one header and one total; the labels read as above; both seconds toggles work.
- [x] **4.7.3 Docs consistency pass** (owner request after 4.6.2; docs only). SPEC §9.10 Content / Settings and the §9.9 / 4.10 site label follow 4.7.2; §7.3 `site` describes the popup's own-tab URL (4.7.1); §7.1 "Dev and prod side by side"; TASKS: release 0.4.0 (4.11), 5.7 reworded, 4.9.1 (Chrome dialogs not private), 4.9.2 (DEV badge, "Tracker not running"); DESIGN.md: light theme P.2, mockup list, "Not built yet", overlay labels and Combined dedupe; PERF.md budget wording; RELEASE.md: extension install / reload, push step, side-by-side check.
  *Done when:* the fixes are listed in the commit message and the report.
- [x] **4.8 Dashboard strip: fit to active hours** (owner request after 3.5.2; dashboard, not browser). An option on the day timeline card to fit the strip to the active hours (first to last tracked minute of the day, with a small padding, e.g. 15 min rounded out to the hour) instead of the full day; hour labels follow the shown span; the week view fits all seven strips to one shared span. Its default comes from Settings (P.3).
  *Done when:* tests for the fitted span (padding, rounding, empty day → full day, week → shared span) and for ticks on a fitted span; **manual check:** a day used 09:00–23:00 fills the strip with those hours. The toggle is "Whole day / Active hours" on the timeline card (mockup `design-p4-dashboard.html`).
- [x] **4.9 Detailed lite** (owner request at the start of phase 4, so details are visible before phase 7; §9.2). The Detailed level is enabled with simple lists for the selected range: **Browser** → sites, each expandable to its pages/videos (title + time); **Apps** → apps, each expandable to window titles (title + time); **Games** → games with played / AFK. Plain lists with bars, sorted by used time, top 20 per level with "show more". No heatmap, focus sessions, context switches or game sessions: those stay in 7.5, which later extends this view instead of replacing it. Intermediate stays disabled (7.4). No PIN until phase 6 adds it (§6.5).
  *Done when:* query tests for the detail lists (sites → URLs, apps → titles, games played / AFK, alias and private entries not expandable, limits and "more" counts); **manual check:** Detailed shows today's sites and expands YouTube into its videos.
- [x] **4.9.1 Chrome dialogs are not private time** (owner check of 4.6.2; §7.4). Native Chrome dialogs (folder picker of "Load unpacked", Save as, print) take the focus, so the extension reports `focus_none` and their time counts as Private time. Tell them apart by window class: the sampler reads the foreground window's class (`GetClassNameW`, cached with the window), and a browser window that is not a browser frame (`Chrome_WidgetWin_1`; dialogs are `#32770`) is never private: it is "no extension data" (window title as usual).
  *Done when:* attribution tests (`focus_none` + dialog class → no data; + frame class → private) and a platform test reading the class; **manual check:** "Load unpacked" → folder picker for 30 s adds no Private time.
- [x] **4.9.2 Dev extension marker and quiet "Tracker not running"** (owner request with 4.7.3; §7.1). The dev extension shows a "DEV" badge on its toolbar icon (`chrome.action.setBadgeText` when `FLAVOUR === "dev"`, badge color from the tokens' accent); the popup says "Tracker not running" instead of "App not running". Check no console errors or retry storms while the tracker or the host is missing.
  *Done when:* an extension test for the flavour badge and the popup text; **manual check** (also in RELEASE.md): prod and dev extensions loaded at once, both trackers running; browse; each popup shows its own tracker's data; quitting dev leaves prod working and dev's popup says "Tracker not running".
- [x] **4.10 Live seconds for sites** (owner request after 4.7; §9.9 live updates, §7.5, §9.10; after 4.9, before the 0.4.0 release). 1) The 1 s `live` event (3.5.1) also carries the current site and, in Detailed, the current page/video, with its live time on top of the stored totals; privacy-filtered like the label (domain only for the site; no site or page for alias, private or "no extension data" time; page titles only where Detailed may show them). 2) Dashboard, Today only: in the Browser block and in Detailed lite (4.9) only the row of the current site (and its current page/video) ticks with seconds; all other rows stay still. Same no-double-count rule as 3.5.4: stored (up to `settled_ms`) + live = shown, across flushes and tab switches. 3) Popup: while it is open, the app sends the current site's time once a second (4.7's popup already asks every second with `get_status`; check it ticks with seconds and stops when closed); nothing when it is closed. 4) Overlay: the site line ("youtube.com · 7 min 12 s", label from 4.7.2) ticks too.
  *Done when:* tests that stored + live = shown for the site and the page across a 10 s flush, a tab switch (site A → B → A) and pending time, and that alias / private / no-extension-data time adds nothing; payload tests for the new `live` fields (privacy); **manual check:** on Today with YouTube in front, only the youtube.com row (and the current video in Detailed) ticks; the popup and the overlay site line tick; switching tabs moves the ticking row without a jump in either total.

- [x] **4.10.1 Dashboard seconds and refresh** (owner check of 4.10; §9.1, §9.9). 1) A live row flickered "14 min 15 s" → "14 min" → "14 min 17 s" around the 10 s save: seconds were shown only on the row marked `current`, and right after a flush there is no live piece to mark. 2) Settings → General → "Show seconds" (`dashboard.show_seconds`, default on): every dashboard duration shows seconds, any range; off: minutes. 3) `live_now()`: when the window opens, gets the focus or becomes visible, the dashboard takes the live payload at once, so time not yet saved shows immediately. The Detailed lists query up to the live event's settled point themselves, together with the totals. 4) The sidebar is fixed to the window height; only the main column scrolls.

- [x] **4.10.2 Overlay labels, pill and totals check** (owner check of 4.10; §9.10). 1) Today's total says "Used today" (as the dashboard), not "All apps". 2) Pill (A): with a site shown, the browser name is left out and the site is never cut. 3) Check that overlay, popup and dashboard agree at the same moment (Used today, Browser, site) and write down where they can differ (SPEC §9.10 "Totals agree"; a test pins equality for one snapshot). The session timer stays a clock ("0:00:22"): the spec says so (§9.10 Session); owner to decide.

- [x] **4.10.3 Notification counters in page titles** (owner check of 4.10; §5.1, §7.4). A leading counter like "(170) " (YouTube, X, Facebook…) is stripped from tab titles before they are stored (so one page keeps one title), and from stored browser titles in the Detailed lists (old data; rows that differ only by it merge). Other apps' titles are left as they are.

- [x] **4.10.4 "Now" highlight** (owner request after 4.10.3; §9.2, mockup `design-now-highlight.html`). The row in front (site / page / app / game / alias / Private time) stands out on Today's day view: violet `--now` (#a78bfa, used nowhere else) bar with glow, faint row tint, 3 px left stripe, bold name, pulsing NOW pill (no pulse with reduced motion); in Detailed both the parent and the current child. Rust names the row (`live.now.row`, `now.page`) so it survives the 10 s saves. Also: game rows follow the seconds setting (missed in 4.10.1).

- [x] **4.10.5 Compact pill clock** (owner request after 4.10.3; §9.10). The session clock shows "0:22", "12:05", and hours only from the first hour on ("1:02:33"); one formatter, so the Card and Blocks clocks follow.

- [x] **4.11 Release 0.4.0** (end of phase 4). Version `0.4.0` in all manifests, `CHANGELOG.md` entry (browser extension and native host, top sites with badges, site in the Now bar / overlay, popup, Settings → Tracking, overlay clarity and seconds, strip fit, Detailed lite, live site seconds), tag `v0.4.0`, installer per `docs/RELEASE.md` (it now bundles `native-host.exe` and `browser-extension/`). After the release, the 0.4.0 post-release checks in `docs/RELEASE.md` ("show more" past 100 rows).

- [x] **4.12 Several Chrome profiles** (owner question after 0.4.0; §6.6, §7.3, §7.4; before phase 5). Several extension instances (one per profile) already connected at once and a window was matched by title. Checked 0.4.0: a profile without the extension counted as Private time (the other profiles' `focus_none`), and on a title mismatch another profile's `focus_none` could win. Now private only when an extension reports `incognito` (manifest `"incognito": "spanning"`, so "Allow in Incognito" can be turned on; incognito tabs never send URL, title or ids, nor in `audible` or the popup URL). `focus_none` never decides for another profile's window; a window every connected instance disowns is "No site data" **without its title** (owner choice: it may be incognito with the switch off). `hello` carries `incognito_allowed`; Settings → Tracking shows "N profiles" and "Allow in Incognito on/off", plus the hint "Install the extension in each Chrome profile to see its sites; turn on Allow in Incognito so private windows count as Private time." (also `docs/RELEASE.md`). Tests: two and three profiles, mismatch, incognito, a profile without the extension (no title stored), extension messages.
- [x] **4.13 Release 0.4.1** (patch per `docs/RELEASE.md`): version `0.4.1`, CHANGELOG, installer, tag `v0.4.1`; owner pushes.
  *Done when:* **manual check** on the owner's PC: installing over 0.4.0 keeps the data and leaves a `tracker-0.4.0-…` backup; the prod extension loads unpacked from `%LOCALAPPDATA%\Activity Tracker\browser-extension\` and Settings → Tracking shows Chrome connected; dev and prod extensions side by side as in RELEASE.md; the owner pushes with `git push origin master --tags`.
- [x] **4.14 Autostart on for new installs** (owner request; §9.7, §10; for the next release shared with a friend). On the first start of the installed app, when there is no database yet, "Start with Windows" is turned on. An upgrade, or a reinstall over kept data, leaves the setting alone. Dev never does it.
  *Done when:* tests: prod without a database turns it on, prod with one and dev never touch the Run key; a failure does not stop the start. **Manual check** (at the release): a new install shows "Start with Windows" on; updating with it off keeps it off.

## Phase 5: Passive state, gamepad, per-app thresholds, background layers

- [x] **5.1 Audio source.** Render-session enumeration (2 s cache), peak meters, process-family attribution (§2.4), 5 s hysteresis.
  *Done when:* unit tests for family matching and hysteresis pass; **manual check:** a YouTube video playing in Chrome is reported audible for `chrome.exe`.
- [x] **5.2 Fullscreen + mic sources.** Rect-vs-monitor check, shell exclusions; capture-session activity.
  Fullscreen is ignored for a browser tab the extension reports (owner rule, §4.2.1; applied in 5.4).
  *Done when:* an `#[ignore]` smoke test reports fullscreen for F11 Chrome and mic for a voice recorder app.
- [x] **5.3 Gamepad source.** XInput polling with deadzones and a slow re-probe of empty slots.
  *Done when:* unit tests for deadzone/packet logic pass. (No manual check: the owner has no gamepad.)
- [x] **5.4 Passive state + policies.** Signal flags in pending runs, `passive_reason` bits, policy `all/mic_only/none`, extension tab `audible` overrides process audio. Default thresholds and policies per app kind (browser 300 s, game 60 s; case 6 needs them; moved here from 5.5).
  Owner rule for video (§4.2.1): no input + a video playing in a visible tab of a non-minimized window → passive, also muted, not fullscreen or in another window than the focused one; paused or ended → AFK. The extension reports it: content script `video.js` on all pages, message `video {playing}`. Passive cap: no input for more than `afk.passive_cap_h` (default 3 h, Settings → Tracking) → AFK.
  *Done when:* §4.4 cases 5, 6, 7, 16, 17 and 18 pass; extension tests for the video script; **manual check:** a muted YouTube video, not fullscreen, turns Passive after 5 min without input; paused, it turns AFK.
- [x] **5.4.1 Video in pages already open, small silent videos** (owner's checks 1 and 3 of 5.4 failed; §4.2.1). Cause: the YouTube tab used for both never sent a `video` message, as `video.js` was not running in it (Chrome runs content scripts only in pages loaded after the extension). Not the 5 s hold: the app keeps `playing` until `false`. Now the service worker runs `video.js` in the open pages when it starts (`scripting` + host permissions). A silent video counts only when large (30 % of the viewport or 400,000 px). The dev log shows `playing`.
  *Done when:* tests: 7 min of muted video in the focused tab → passive; a video in a window without focus + another app in front → passive; a second copy of the script takes over; small silent videos do not count. **Manual check:** checks 1 and 3 again, without reloading the tabs.
- [x] **5.4.2 TASKS cleanup** (owner request; docs only). 4.10's "Done when" is back under 4.10 (it sat under 4.10.3); 4.13's says installing over 0.4.0, not 0.3.1.
- [x] **5.5 Per-app thresholds and kinds.** Resolution order (§4.2; the kind defaults are in since 5.4), the global/browser/game threshold settings, `apps.kind`/threshold/policy editing in Settings (AFK tab). Kind detection and `app_set_kind` exist since 3.4.1; this task adds their UI, including "back to automatic".
  *Done when:* case 13 passes; **manual check:** set a game to 30 s and confirm AFK after 30 s idle in it.
- [x] **5.6 Background layers.** `bg_watch` (other monitor + audible, or audible non-focused browser tab) and `bg_audio`.
  *Done when:* case 14 passes; **manual check:** a video on monitor 2 while typing on monitor 1 yields `bg_watch` segments and the main segments stay `active` in the editor.
- [x] **5.6.1 Watching and Listening by what can be seen** (owner's check of 5.6/5.7; §3.3). Watching = a tab whose video the extension sees, or a visible non-music, non-browser window on another monitor; every other sound = Listening. `audible` messages carry `audible` and `video` per tab and are checked every 2 s; covered windows are told from visible ones; the background card ticks every second.
  Findings: (2, 5) background time was recorded during pending time, but the card re-queried only when the settled point moved, which pending time holds still. (3) The focused app's 180 s had not passed in the owner's test, and long-open YouTube tabs had no working `video.js` (why is not known), so it is now asked for and run again when a tab is shown or plays. (5) The dev extension was still the 5.4.1 copy: after a change in `browser-extension/`, run `pnpm ext:dev` **and** reload it in Chrome.
  *Done when:* tests: background through pending, AFK and passive at a 30 s threshold; music apps never watched; a covered tab turns to Listening; a tab that starts playing is sent without a tab switch and after `resync`. **Manual check:** YouTube on monitor 2 is Watching, covered it is Listening; Spotify and YouTube Music are Listening; the card ticks every second.
- [x] **5.7 UI for passive/background.** The summary bar, its legend, the day strip and the Games block's played / passive / AFK bar already show passive time (3.4, 3.5.2); left: check them with real passive data from 5.1–5.4 (and the overlay's state bar), and add a background total card.
  *Done when:* **manual check:** watching a 5-min video without input shows ~5 min passive, not AFK.
- [x] **5.8 Dev extension copy never stale** (owner request after 5.6.1). `pnpm tauri dev` runs `ext:dev` first; it says whether the copy changed, so that it is reloaded in the browser. CLAUDE.md and RELEASE.md say so.
  *Done when:* starting dev after an edit in `browser-extension/` updates `browser-extension-dev/` and prints the reload reminder; starting it again prints "up to date".
- [x] **5.9 Every release is shareable** (standing owner rule; §10.1, CLAUDE.md, RELEASE.md). Checklist in RELEASE.md and `pnpm release:check`. Fixed for it: `native-host.exe` needed `VCRUNTIME140.dll` (missing on a fresh Windows), both exes held build paths with the user name; Settings → Tracking explains the extension setup for any browser, the "all websites" access and the reload after an update, and warns while the extension is of another version; the Browser block says where sites come from while there are none.
  *Done when:* `pnpm release:check` passes on a release build; the first-run screens are readable without data.
- [x] **5.10 Release 0.5.0** (end of phase 5). Version `0.5.0`, CHANGELOG, installer, tag `v0.5.0`, per `docs/RELEASE.md` with its "Shareable release" checklist; includes autostart for new installs (4.14). The owner installs and pushes.
  *Done when:* the checklist is run and its results are in RELEASE.md. **Manual check** (open): the 0.4.1 → 0.5.0 upgrade and the passive cap on the owner's prod. Deferred until a release is shared: first start on a fresh account, Windows 10, SmartScreen and antivirus (P.4).
- [x] **5.11 Keep released installers** (owner request). Each release's installer is copied to `releases/<version>/` (gitignored) and never overwritten; RELEASE.md and CLAUDE.md say so; 0.5.0 is marked "not checked on a fresh account".
  *Done when:* `releases/` holds the installers of 0.3.0 to 0.5.0, with the same hashes as in `target/`.

## Refactor (before phase 6)

Owner request after 0.5.0. Audit (R.1), quick fixes (R.0), rules (R.2), design (R.3) and plan (R.9) come first; the work itself is R.10–R.19, with a release after step 4 and one at the end.

- [x] **R.1 Audit of the current code** (docs only). `docs/ARCHITECTURE.md`: how the code is built today. `docs/AUDIT.md`: findings in 12 areas with place, reason, severity and fix size; what blocks features that can be turned off, and what would block plugins.
  *Done when:* both files exist, every finding has a place, severity and size, and the summary lists the top 10 and the health per area. **Owner review:** done (Dec 12), see R.0.

- [x] **R.0 Quick fixes from the audit** (owner, after R.1). One commit each; IDs are those of `docs/AUDIT.md`. Owner decisions: O1 is high (privacy is the core promise); data of a switched-off feature is kept and shown, the feature writes nothing new, and switching privacy off never reveals hidden names.
  - [x] **R.0.1 Toolchain (R10, L3).** The correct `rust-version`; the yanked `serde` versions updated.
    *Done when:* `rust-version` is the real minimum of the code and the locked crates; `cargo audit` or the lock file shows no yanked `serde`.
  - [x] **R.0.2 Browser titles (O1).** A browser window's title is never stored before its tab is confirmed: no fresh report → no title, as for windows no extension reports.
    *Done when:* tests cover a late incognito report, another profile's older tab, a connected extension without a tab, and no extension; no title reaches `titles`.
  - [x] **R.0.3 Database can't be opened (R1).** A clear message box (damaged, newer version, other), then exit.
    *Done when:* tests cover each message; a damaged and a newer file are tried with a real build.
  - [x] **R.0.4 Old backups (R6).** An old backup that can't be deleted is logged and doesn't stop the start.
    *Done when:* a test with a locked old backup gets its new backup.
  - [x] **R.0.5 Panic log (R2, minimum).** A panic hook logs thread, message and location before the abort; never titles or URLs. The restart of a crashed source stays in 7.9.
    *Done when:* a test shows the logged line; a panic in a release build reaches `tracker.log`.
  - [x] **R.0.6 Query cost (P1).** An index that makes `end_ms > from` cheap, without a longest-segment limit.
    *Done when:* measured before and after on a copy of the real data and on that data grown to a year; numbers in `docs/PERF.md`.
  - [x] **R.0.7 Overlay totals (P5).** The overlay keeps its stored totals and queries again only when the settled point moves.
    *Done when:* a test shows no second query for the same settled point and equal results; measured as R.0.6.
  - [x] **R.0.8 Licenses (L1).** MIT `LICENSE` for the app; third-party notices (Rust, npm, font licenses) generated by tools, in the installer and in Settings → About.
    *Done when:* the notices cover every shipped crate, npm package and font; a check fails when they are out of date.
  - [x] **R.0.9 Handoff (X2).** The note at the top of this file is current.
  - [x] **R.0.10 Owner review of R.0.** All accepted. The license names Pohranychnyi Oleksandr; two decisions added to 6.0; R.6 added; a shell rule in CLAUDE.md.
    *Done when:* `LICENSE`, the notices and Settings → About show the name.

- [x] **R.2 Rules that enforce themselves** (refactor step 2; tooling and docs, no product code). `docs/QUALITY.md` explains all of it. Limits in Clippy, ESLint (now also for the extension and scripts) and jscpd; a size check for files, structs, types and components; old violations listed in `quality/baseline.json` with their audit IDs; `pnpm check:all`; Claude Code hooks; an optional pre-commit hook; a short `CLAUDE.md` and one per area.
  *Done when:* `pnpm check:all` passes; a new violation, a worse old one and a grown list each make it fail; both hooks were tried with a bad file.

  - [x] **R.2.1 Owner review: nesting.** R.2 is accepted. `excessive_nesting` goes from 4 to 5: a method may nest three blocks.
    *Done when:* the baseline lost the entries that are fine now, and gained none.
  - [x] **R.2.2 TypeScript types from Rust (T3, C2).** The types of commands and events are generated from the Rust DTOs; a check fails when the generated files are out of date. A big migration of the hand-written types becomes its own task.
    *Done when:* a renamed Rust field makes `check:all` fail.
    *Result:* all 56 types are generated, so no migration is left. What stays by hand is the command list (R.7).
  - [x] **R.2.3 Async commands (P2).** A check that every `#[tauri::command]` is async; today's sync ones are in the baseline.
    *Done when:* a new sync command makes `check:all` fail.
  - [x] **R.2.4 Size tokens in CSS (U6, U7).** stylelint: `font-size` and `border-radius` only through tokens; old raw values in the baseline.
    *Done when:* a new raw value makes `check:all` fail.
  - [x] **R.2.5 Unused code (C14).** knip in `check:all`; old findings in the baseline.
    *Done when:* a new unused export makes `check:all` fail.

- [x] **R.3 Target architecture** (refactor step 3; docs only, no code). `docs/TARGET-ARCHITECTURE.md`: a small core that is always on, modules that can be switched off at runtime, boundaries the compiler checks, the Collector split up, and room for plugins, a widget grid and a generated settings page. Two or three options with diagrams, pros and cons, effort, risks, and the effect on tests, speed and phases 6/7; one is recommended.
  *Done when:* every high and medium finding of `docs/AUDIT.md` is solved by the design or assigned to a task, and the owner has chosen an option. **Owner decisions (Dec 12):** option C; privacy off leaves existing rules working; steps 1–4, then phase 6, then 5–8 (changed on Dec 13: all steps before phase 6); sound and microphone are two switches. Recorded in its section 9.

- [x] **R.9 The plan for steps 1–8** (refactor step 4; docs only). R.10–R.19 below; every audit finding has a task or a reason (`docs/AUDIT.md`, "Where each finding goes"); phases 6–8 checked against the new architecture.
  *Done when:* every finding has a task or a reason, and every entry of `quality/baseline.json` is assigned to exactly one task. **Owner review:** approved (Dec 13), with a stricter R.10.2 and the new order.

R.6, R.7 and R.8 from earlier plans are now part of the steps: R.6 → R.14.2, R.7 → R.16.2, R.8.1 → R.17.4, R.8.2 → R.17.8, R.8.3 → R.15.1, R.8.4 → R.15.5 and R.16.3, R.8.5 → R.19.2.

### Steps 1–8: how to work

Design: `docs/ARCHITECTURE.md` (the target document of R.3 was merged into it in R.19.3). For every task below:

- **Nothing changes for the user,** unless the task says so under *Changes*.
- **The safety net** (R.10) is described in `docs/QUALITY.md`: recorded days for the collector, a generated year for the statistics.
- **Existing tests are moved, not rewritten.** A changed expectation is a changed behavior: stop and ask.
- **Every change under *Changes* also goes into `CHANGELOG.md`,** under the next release, in the same commit.
- **Baseline** names the entries of `quality/baseline.json` that are gone afterwards. "None" means a task without old violations; the list still may not grow.
- **Docs in the same commit:** `docs/ARCHITECTURE.md` describes the code as it is after the task, with stale parts removed. A behavior that changes is updated in the spec.
- **Performance** (owner, Dec 13): a full `pnpm perf run` before 0.5.1 and before 0.5.2, a quick one after step 5, none after other steps (`docs/PERF.md`). Anything measurably slower is reported to the owner, not left for later.
- Sizes: S up to half a day, M one to three days.

| Step | Tasks | Baseline entries after it (221 today) |
|---|---|---|
| 1. Safety net | R.10 | 217 |
| 2. Crates | R.11 | 213 |
| 3. Collector | R.12 | 202 |
| 4a. Settings | R.13 | 196 (is 195) |
| 4b. Reading | R.14 | 156 |
| **Release 0.5.1** | R.14.5 | 156 |
| 5. Modules | R.15 | 143 |
| 6. Shell | R.16 | 125 |
| 7. UI | R.17 | 20 |
| 8. Overlay widgets | R.18 | 6, all low |
| Loose ends, guide (D.2), **release 0.5.2** | R.19 | 1: the allowed `expect` at startup |

### Step 1: safety net

- [x] **R.10.1 Collector tests in their own file (T7).** S. `collector/tests.rs`. The file in `proptest-regressions/` moves along, or its saved cases are no longer run.
  *Baseline:* −1: `too_many_arguments` of the test helper `bg` (S8).
  *Done when:* the same 96 tests run from the new file, and the saved cases are still read; all tests green, `check:all` passes.
- [x] **R.10.2 Recorded days.** M. A generator makes 1,000 random days from fixed seeds. Owner: they must cover the hard cases: pending time and the AFK rewrite, passive signals and the cap, away (lock, sleep, disconnect), gaps and clock jumps, pause, browser tabs with incognito and disowned windows, background layers; which cases are covered is listed. Today's collector writes its rows and live snapshots for them to a committed file (under 1 MB): all of them as fingerprints, the first 12 days in full. Every later collector has to give the same. So no second copy of the old collector is kept; new random days are covered by the property test.
  *Baseline:* none.
  *Done when:* each kind of event occurs in the recorded days; a deliberate error in merging, pending time and background layers each makes the test fail; all tests green, `check:all` passes.
- [x] **R.10.3 Large history (T4).** S. A generated year in the query tests. They compare results with a simple reference sum, and check how many rows SQLite visits, not the time, so that they don't depend on the PC.
  *Baseline:* none.
  *Done when:* removing the index of migration 003 makes it fail; all tests green, `check:all` passes.
- [x] **R.10.4 No test depends on real time or CPU load (T5)** (owner, Dec 13; brought forward from R.12.6). The sampler is split into one tick, which the tests call themselves, and the loop that waits. Other tests wait for the event they need; a time limit only ends a test that hangs.
  *Baseline:* −3: `run_sampler` (S8) and a test's `redundant_clone` (C16) in `runtime.rs`, `wait_message` (S10).
  *Done when:* the tests of the runtime, the pipe, the system events and the native host pass 20 times in a row with three busy processes per core; all tests green, `check:all` passes.
- [x] **R.10.5 Performance guard** (owner, Dec 13). `pnpm perf` keeps a build and measures saved builds in turns: collector tick, Win32 sample, queries, and the running app idle, with overlay, with dashboard, with both. Baseline from before step 2 in `docs/PERF.md`. An identifier below the dev one now counts as dev, so the measured app never touches dev or prod data.
  *Baseline:* none.
  *Done when:* the same build measured twice shows how large the chance differences are; dev and prod app keep running meanwhile; all tests green, `check:all` passes.

### Step 2: crates

Only moves. The new crates are in `crates/`. Until R.12.5 the engine still depended on `tracker-browser` and `tracker-signals`.

- [x] **R.11.1 Break the cycles first, inside `tracker-core` (A2, A3, A6, C5, C14).** M. Source traits, event types and snapshot types leave the runtime and collector. The shell creates the Win32 sources, not the runtime. Site and URL rules leave `browser`. One browser list; migration 002 stays as it is. The shared error type lets go of SQLite: the store gets an error type of its own, because a crate can't add a conversion between two foreign types. `model.rs` is split by topic. Unused `duration_ms` is removed.
  *Baseline:* −3: `max-file-lines` of `model.rs` and `runtime.rs` (S11), a copy between `overlay/view.rs` and `stats/today.rs` that was only similar imports (C17).
  *Done when:* no import cycle is left between the future crates; adding a browser means editing one list; all tests green, `check:all` passes.
- [x] **R.11.2 `tracker-base`, `tracker-store`, `tracker-stats` (D4, R8, T6).** M. `SegmentStore` moves next to its SQLite implementation. File errors of the backup get their own variant. `repo.rs` is split by table. The test that scans log calls for titles and URLs has to cover all crates.
  *Baseline:* −1: `max-file-lines` of `repo.rs` (S11).
  *Done when:* a log call with a title in any crate makes that test fail; all tests green, `check:all` passes.
- [x] **R.11.3 `tracker-win`, `tracker-signals`, `tracker-browser`.** M. `unsafe` only in `tracker-win`, `#![forbid(unsafe_code)]` in the other crates. `native-host` uses only `tracker-browser`.
  *Baseline:* none.
  *Done when:* `cargo tree -p native-host` shows no SQLite, and its size is in `docs/PERF.md`; all tests green, `check:all` passes.
- [x] **R.11.4 `tracker-overlay`, `tracker-engine`; `tracker-core` is gone (A2, A3, X3).** M. The Rust version number is in one place (`workspace.package`); the release check compares it with the three JSON files. Scripts, devtools, type generation and license notices use the new paths. `crates/CLAUDE.md` replaces `tracker-core/CLAUDE.md`.
  *Baseline:* none.
  *Done when:* the crates depend on each other as in section 5 of the target, apart from the exception above; a release build starts, records and upgrades a copy of a 0.5.0 database; all tests green, `check:all` passes.
- [x] **R.11.5 Split the spec, remove stale docs (X1, X6, O2, O5, O6).** M. Docs only.
  - `docs/SPEC.md` becomes the short core: scope, process model, rules for modules, sampling, input, segments, states, pause, quality goals, and a list of the other files.
  - One file per crate or module in `docs/spec/`:

    | File | From today's sections |
    |---|---|
    | `store.md` | 5 (tables, settings keys), backups from 10.1 |
    | `stats.md` | 5.2, 8, live time from 9.9 |
    | `signals.md` | 2.4, 3.3: sound, microphone, fullscreen, gamepad and background, one part each (they share a crate) |
    | `browser.md` | 4.2.1 (video), 5.1, 7 |
    | `overlay.md` | 9.10 |
    | `app.md` | 9.1–9.3, 9.7, 9.8: window, dashboard, settings, tray, autostart |
    | `privacy.md`, `categories.md`, `reports.md` | 6 and 9.6; 5.3, 7.6 and 9.5; 9.4 |

  - Section numbers stay as they are, so the roughly 370 references in the code still lead somewhere; `SPEC.md` says which file holds which number.
  - Removed: the repository layout (`ARCHITECTURE.md` has it), the command list (the generated types have it), task numbers and the history of decisions. Release steps stay only in `RELEASE.md`. What isn't built yet is marked as planned.
  - `REVIEW.md` is deleted, after a check that each of its points is done or a task.

  *Baseline:* none.
  *Done when:* a script run once shows that every `§` used in the code and docs exists in exactly one file; no rule got lost (old and new compared section by section); all tests green, `check:all` passes.

### Step 3: the Collector

The recorded days (R.10.2) give the same rows after each task.

- [x] **R.12.1 `TimeGuard` and `Presence` (D1).** S. Late samples, gaps and clock changes; away and paused.
  *Baseline:* −1: `unnecessary_wraps` of `on_clock_jump` (C16).
  *Done when:* both have their own tests without a database; recorded days equal; all tests green, `check:all` passes.
- [x] **R.12.2 `MainTrack`, `SideTracks`, `Journal` (D1).** M. Open segments on one side, batches and transactions on the other. Only the `Journal` knows what is settled.
  *Baseline:* no entry gone yet; the numbers of `Collector` fall.
  *Done when:* a test with a failing store loses nothing and writes nothing twice; recorded days equal; all tests green, `check:all` passes.
- [x] **R.12.3 `IdleJudge` (D1, R5).** M. *Changes:* if a rewrite fails, the pending time is kept and tried again, and no longer stays `active`.
  *Baseline:* no entry gone yet; the numbers of `Collector` fall.
  *Done when:* a test with a store that fails during the rewrite ends with the right states; recorded days equal; all tests green, `check:all` passes.
- [x] **R.12.4 `Draft`, the privacy gate, `Dictionary` (D1).** M. Names get an id only as a `Cleared` sample, and only the gate makes one. For now it handles incognito windows.
  *Baseline:* no entry gone yet; the numbers of `Collector` fall.
  *Done when:* a test that must not compile shows that a draft can't reach the dictionary; background layers pass the gate too; recorded days equal; all tests green, `check:all` passes.
- [x] **R.12.5 Stages: browser, video, background (D1, D2, S6, S7).** M. The shell passes them in, so the engine no longer depends on them. Tabs reach the browser stage through a small lock of fixed size, not through the collector's channel.
  *Baseline:* −3: two entries of `process_heartbeat` (S7), `BrowserTabs::on_event` (S9).
  *Done when:* the engine depends only on `tracker-base` and `tracker-store`; its tests also run without any stage; recorded days equal; all tests green, `check:all` passes.
- [x] **R.12.6 `LiveView` and the message loop (D1, S5, S7, S11, C14).** M.
  *Baseline:* −7: file, methods and fields of `Collector` (D1); `live_snapshot` (S5), `push_clipped` (S8), `Sessions::observe` (C16); in `runtime.rs`: `run_collector` (S7).
  *Done when:* `Collector` has at most 12 fields and 15 methods and only orders the calls; recorded days equal; all tests green, `check:all` passes. The manual check (dev next to prod) is part of R.14.5 (owner, Dec 13).
- [x] **R.12.7 Background time in the live totals (R11).** S. OK of the owner, Dec 13. The live snapshot leaves closed segments of the background layers out of the `main` time. *Changes:* the live totals no longer jump up for a few seconds when a song or video in the background changes.
  *Baseline:* none.
  *Done when:* a test with a background source that changes between two writes shows no extra time; in the recorded days only live snapshots differ, no row, shown by a comparison before they are written again; `days.txt` in a commit of its own; `check:all` passes.

### Step 4a: settings

- [x] **R.13.1 The settings table (A5, C6).** M. One entry per setting: key, type, default, limits, module. Reading, checking, writing and "back to default" come from it. Each crate lists its own settings, the shell joins the lists. Entries also say whether the UI may write them: the one write command must never reach keys such as the app version, and later the PIN.
  *Baseline:* −1: `max-file-lines` of `overlay/settings.rs` (S11).
  *Done when:* for every key a test covers the default, the limits and a damaged value; values written by 0.5.0 are read unchanged; all tests green, `check:all` passes.
- [x] **R.13.2 One way to apply a setting (A5, P4, O4).** M. `settings_get` and `settings_set`, both async, replace the single commands. Any change, also to an app's kind, threshold or passive rule, reaches the collector as a new `Config`. One write connection stays open. *Changes:* a setting works at once, not after up to 10 s or a restart.
  *Baseline:* −5: `async-command` of `settings_get`, `settings_set_afk`, `settings_set_passive_cap`, `settings_set_show_seconds`, `browser_set_popup_seconds` (P2).
  *Done when:* tests show each kind of change in the next sample; dragging the opacity slider opens no database; the 10 s re-read is gone; all tests green, `check:all` passes.

### Step 4b: reading

- [x] **R.14.0 When to measure** (owner, Dec 13; docs only). Performance is measured before 0.5.1, before 0.5.2 and, shorter, after step 5; no longer after every step.
  *Done when:* `docs/PERF.md` and `docs/QUALITY.md` say so.
- [x] **R.14.1 Async commands, two readers (P2, P3, R4, C8).** M. Database, registry and file work runs on Tauri's blocking threads. One read connection for the live emitter, one for commands. One helper for the snapshot, which doesn't hold the runtime's lock while it waits. Writes keep their order.
  *Baseline:* −26: `async-command` of the other 24 commands (P2), two copies in `src-tauri/src/browser.rs` (C8, C17).
  *Done when:* a test with a slow query shows that other commands and the pause still answer; all tests green, `check:all` passes. **Manual check:** tray and windows react while a month loads.
- [x] **R.14.2 One definition of counted time (D5, C3, C7, C15, P8).** M. Which layer, which block, what is hidden: one place, used by all queries. Also old days (was R.6): since migration 003 a day from a year ago takes 121 ms instead of 1 ms, because the queries name the index. Try `ANALYZE`, or choose the index by the age of the range. Measure whether `seg_start` is still needed; dropping it would go into phase 6's migration.
  *Baseline:* −6: `stats_block_detail` (S5), `sites` (S9), the helper `site_seg` (S8), three copies in `blocks.rs`, `strip.rs` and `top.rs` (C7, C17).
  *Done when:* a test adds a row that doesn't count, and it is missing in **every** statistic; results equal those of before on the large history; `pnpm db:measure`: old days are fast again and today is no slower, numbers in `docs/PERF.md`; all tests green, `check:all` passes.
- [x] **R.14.3 "Used today" once (C1, C12, S5).** M. One Rust function (stored + live) for the tray, popup and overlay. The dashboard keeps its own addition for any range, tested against results that the Rust tests write to a file.
  *Baseline:* −8: `overlay_data` twice (S5, S8), `live_overlay_with` (S9), file sizes of `stats/live.rs` and `overlay/view.rs` (S11), a copy in `tray.rs` (C1), two in tests (S8, C16).
  *Done when:* Rust and TypeScript give the same totals for the same file; all tests green, `check:all` passes.
- [x] **R.14.4 Commands per window (Z1, O3).** S. Brought forward from step 6, because the PIN (6.4) needs it. Tauri's command manifest gives each window only the commands it uses. The command list moves out of `run`, which may not get longer, so that phase 6 can add commands.
  *Baseline:* no entry gone; the value of `run` falls (S4).
  *Done when:* a test compares the manifest with the registered commands; the overlay gets an error for `settings_set`; all tests green, `check:all` passes.

- [x] **R.14.5 Release 0.5.1** (owner, Dec 13). Per `docs/RELEASE.md`. The first release with the new crates and collector and with migration 003, so the upgrade is tried from every older release. **Before installing it, the owner runs dev next to prod for a few hours and compares the totals** (manual check of R.12.6). The live totals may differ for a few seconds (R.12.7). The owner then runs it on prod for a while.
  *Baseline:* none.
  *Done when:* the checklist is reported point by point; the totals of past days are the same before and after the upgrade.

### Guide (owner, Dec 13: now, before step 5)

- [x] **D.1 Developer guide and decisions** (owner request, Dec 13; docs only). Written for a beginner who knows neither Rust nor the project. It describes the code as it is after step 4; what steps 5–8 change (module switches, shell, UI modules, widget table) gets a short "Planned" box, no detail.
  - **`docs/guide/`:** from the big picture down to each feature and module: what it does, how it works step by step, how data flows, why it is built this way; diagrams, a glossary.
  - **`docs/decisions/`:** one ADR per important decision so far (Rust + Tauri, SQLite, one process, Raw Input, retroactive AFK, native messaging, privacy gate, option C, ratchet baseline, …): context, options, decision, consequences.
  - **Examples everywhere:** worked ones with times and database rows (AFK, passive video, tab switch, lock and unlock, clock jump, pause), made by running them through the collector; short code quoted from the files and explained line by line; how-to pages as numbered steps with code (add a setting, a signal, a statistics query; cut a release).
  - **Format:** mdBook with Mermaid and callouts, `pnpm docs:serve` and `pnpm docs:build` (`docs/QUALITY.md`). Works offline, light and dark, readable on a phone, links the Rust API docs.
  - **Structure:** many short pages. Sidebar (`docs/SUMMARY.md`): Start here · Big picture · Features (one page each) · Modules (one page per crate) · How-to · Decisions · Glossary.
  - **Every page:** an "In short" box (3–5 lines) at the top; short sections, diagrams, "Why" and "Watch out" boxes; deep details folded; "Read next" at the end. One or two screens; longer pages are split.
  - **The reader knows Java well** (owner, Dec 13): a short "If you know Java" box where a comparison makes something click. The guide never depends on it.

  In five parts, one commit each (parts 3–5 without a stop between them: owner, Dec 13):
  - [x] **D.1.1** Site, Start here, Big picture, Glossary.
  - [x] **D.1.2** Features. Approved (owner, Dec 13). The clock set back stays as it is: not recording the repeated minutes is right.
  - [x] **D.1.3** Modules and How-to. The recipes for a setting, a signal and a statistics query were carried out in full, passed `check:all` and were undone.
  - [x] **D.1.4** Decisions: 22 ADRs. Only two comparisons of options were recorded at the time (crates, overlay); the other pages say that theirs was added later.
  - [x] **D.1.5** Planned (owner, Dec 13), so that the owner can judge planned features before the design sessions (7.0, 6.0, DS.1). One page per planned feature, only from what the spec, this file and `docs/TARGET-ARCHITECTURE.md` say; no new decisions. Each page: a "Planned" banner, "In short", how it is meant to work with an example, what is decided, what is open (as questions, with the options so far), the task numbers.

  *Done when:* every feature and crate has a page and every decision an ADR; the built site works offline with no request to the network; no link is dead.

### Step 5: modules (after release 0.5.1)

With every module on, nothing changes.

- [x] **R.15.1 Memory and CPU (P9).** S. Measure a release build, with and without sound, microphone, gamepad and background sampling.
  *Baseline:* none.
  *Done when:* the numbers are in `docs/PERF.md` and compared with the budgets; all tests green, `check:all` passes.
- [x] **R.15.2 Module table and host (A1).** M. The table with needs and uses, the function that computes what is in effect, `modules.<id>` in the settings table, the order of switching, and a Modules page in Settings. A module appears there when its task below is done.
  *Baseline:* none.
  *Done when:* the function is tested for every combination of choices; an upgrade leaves everything on that was on; all tests green, `check:all` passes.
- [x] **R.15.3 Sources: sound, microphone, fullscreen, gamepad (A1, D3, S7).** M. A heartbeat carries signal bits. **Sound** and **Microphone** are two modules with two switches. Sound off also ignores the sound a browser tab reports; Microphone off means a call no longer counts as passive.
  *Baseline:* −5: `Win32HeartbeatSource` fields (D3) and its `sample` twice (S7), `wnd_proc` twice (S9).
  *Done when:* a new signal is a bit and a source; each switch is tested alone, and Sound and Microphone in all four combinations; a source that is off makes no Win32 call; all tests green, `check:all` passes.
- [x] **R.15.4 A pipe that can stop (R7, R9, S6, S10, Z2, Z3).** M. Waits can be cancelled. *Changes:* limits for the number of connections and the length of titles and URLs.
  *Baseline:* −8: `serve` three times (S6, S9), `pipe_side` (S10), indexing in `protocol.rs`, `psl.rs`, `pipe.rs` and `registry.rs` (R9).
  *Done when:* 100 starts and stops leave no thread behind, also with a host that doesn't read; all tests green, `check:all` passes.
- [x] **R.15.5 Browser and video as modules (A1, C14, T2, Z5).** M. Browser off: no pipe, no thread, no registry keys. The extension learns "switched off" before the pipe closes, and is told to stop watching for videos. An older extension shows "not running".
  *Baseline:* none.
  *Done when:* tests cover registration, its failure and its removal; browser off also stops video, and on again brings it back; all tests green, `check:all` passes. **Manual check:** switch it off and on with Chrome open.
- [x] **R.15.6 Background layers and overlay as modules (A1).** M. Background needs Sound: without it, it is off too.
  *Baseline:* none.
  *Done when:* the property test switches all modules at random moments: no overlaps, no rows of a module that is off, no time rewritten that was recorded before; all tests green, `check:all` passes.
R.15.7 (privacy as a module) was dropped in 6.0: privacy is always on (§6.7).

### Step 6: shell

- [x] **R.16.1 Commands by module (A7, S8).** M. A command of a module that is off answers `module_off`.
  *Baseline:* −4: file size of `commands.rs` (A7), `detail_in`, `stats_block_detail`, `top_in` (S8).
  *Done when:* each command is in the file of its module; `module_off` is tested per module; all tests green, `check:all` passes.
- [x] **R.16.2 Typed commands (T3, C2, C4, C14).** M. Names, arguments and results are generated from Rust, or checked against it. Core types are sent as they are, without copies. Rows carry their key, made only in Rust. State labels are in one place in the UI.
  *Baseline:* −6: `LIVE_EVENT`, `TRACKING_EVENT`, `MAX_STRIP_DAYS`, `MAX_TOP_LIMIT`, `ErrorCode` (C14), `statsBlockDetail` (S8).
  *Done when:* a renamed command or argument makes `check:all` fail; all tests green, `check:all` passes.
  *Core types:* `TimeRange`, `Block`, `State`, `AwayReason`, `LiveTotals`, `LiveBlocks`, `LiveRow` and the live `Background` are sent as they are (`serde` and an optional `ts` feature in `tracker-base` and `tracker-stats`, as in `tracker-browser`). `TopKey` and `NowLabel` keep a copy: their tuple variants cannot carry a `type` tag. Copies that add a computed field (`used_ms`, `id`) stay.
- [x] **R.16.3 Startup steps and tray (S4, T2, S9, S11, R9).** M. Startup is a list of named steps.
  *Baseline:* −8: `run` (S4); `create`, `dev_icon`, `open_dashboard` and the file size of `tray.rs` (S9, R9, C16, S11); three small ones in `browser.rs`, `build.rs`, `main.rs` (C16).
  *Done when:* tests cover the order and each failing step; all tests green, `check:all` passes.

### Step 7: UI

- [x] **R.17.1 UI tests first (T1).** M. Tests for `useDashboardStats`, the dashboard and settings pages as they are today. Needs a test library and a simulated page: development packages only, not shipped.
  *Baseline:* none.
  *Done when:* polling, late answers, errors and a day change are covered; all tests green, `check:all` passes.
- [x] **R.17.2 Manifests and shell (A1, S2, S8, S11).** M. Each UI module is a folder with a manifest: navigation, settings page, cards. An ESLint rule stops one module from importing another.
  *Baseline:* −3: `StatusBox` (S2), `headerText` (S8), `TopBar` (S11).
  *Done when:* navigation, settings and dashboard contain no module name; a switched-off module disappears at once, and its old data stays visible; all tests green, `check:all` passes.
- [x] **R.17.3 Settings pages (A8, S1, S2, P4).** M. One hook for loading, saving and errors; one row component. *Changes:* a slider saves when it is released.
  *Baseline:* −9: `OverlayPage` five times (S1, C16), `BrowserExtensionCard` (S2; `PassiveCard` went in R.13.2), `linkRows` twice (S9), a copy in `AboutPage` (C17).
  *Done when:* no page has its own code for saving or errors; all tests green, `check:all` passes.
- [x] **R.17.4 Day strip (S2, S3, P6).** M. `smoothBars` in parts and linear.
  *Baseline:* −11: `smoothBars` twice (S3), `DayStrip` (S2), `hoverAt` (S8), nested conditions in three places (C16), four exports of `strip.ts` (C14).
  *Done when:* 4,000 bars take under 5 ms with the same result as before; all tests green, `check:all` passes.
- [x] **R.17.5 Cards and lists (S9, S11, P7, C10, C12).** M. Each card has its own query. Only what changes is drawn again each second.
  *Baseline:* −17: `Dashboard`, `BlockCard` twice, `withLive`, `useDashboardStats` (S9, S11), file sizes of `Dashboard.tsx` and `DetailedList.tsx`, `DetailedRow` (S11), two copies (C10), seven unused exports and types (C14).
  *Done when:* a test counts drawings: a resting card isn't drawn on a tick; all tests green, `check:all` passes.
- [x] **R.17.6 CSS by module, sizes from tokens (U6, U7, U8).** M. *Changes:* a few sizes move to the nearest token, by a pixel or so.
  *Baseline:* −50: size of `App.css` (U8), 43 font sizes (U6) and six radii (U7) in the app.
  *Done when:* no shared file has styles of a single module; all tests green, `check:all` passes. **Manual check:** screenshots before and after.
- [x] **R.17.7 Extension (S9, S11, U1, U6, C12, C13).** M. `lib.js` and `background.js` split by job; popup with tokens and visible focus.
  *Baseline:* −14: file sizes of `lib.js` and `background.js` (S11), `popupView`, `render`, `onMessage` (S9), `formatDuration` (C16), eight font sizes (U6).
  *Done when:* an app from before this task still works with the extension, and the other way round; all tests green, `check:all` passes.
- [x] **R.17.8 Keyboard and contrast (U1–U5).** M. *Changes:* pause menu with arrow keys and focus, strip details by keyboard, readable "away", "desktop" and small text.
  *Baseline:* none.
  *Done when:* tests cover the keys; contrast is at least 3:1 for shapes and 4.5:1 for text; all tests green, `check:all` passes.

### Step 8: overlay widgets

- [x] **R.18.1 Widget table in Rust (A4).** M. Items, default place, size and needed module per widget.
  *Baseline:* −4: file size of `overlay.rs` (S11), `show_panel` twice (S9, C16), `overlay_dto` (C16).
  *Done when:* settings, placing and contents are read from the table; all tests green, `check:all` passes.
- [x] **R.18.2 Widget components, sizes from Rust (A4, C11, S6, C14).** M. Sizes come with the content as CSS variables; the test that compares Rust with the CSS goes away.
  *Baseline:* −10: `Card` (S9), `blockBars` (C16), `Fit` and `labelName` (C14), six font sizes (U6).
  *Done when:* a trial widget needs one table entry and one component (not committed); all tests green, `check:all` passes. From here no high or medium finding is left in the baseline.

### Loose ends

- [x] **R.19.1 Scripts and devtools (S9, R9).** S.
  *Baseline:* −5: `crateTexts` three times, `measure` (S9), `median` (R9).
  *Done when:* `licenses:update` writes the same file as before; all tests green, `check:all` passes.
- [x] **R.19.2 Dependencies (L2, L4).** M. `chrono` is unmaintained: compare replacements for day ranges (daylight saving, time zones) and decide. Small updates; TypeScript 7 is decided separately.
  *Baseline:* none.
  *Done when:* the decision is recorded here; if replaced, the range tests pass unchanged; all tests green, `check:all` passes.
  *Decision (owner, Dec 23):* unsupported dependencies are replaced. `chrono` → `jiff` (`time` handles zones and daylight saving worse). The range tests keep their cases and results; only how they build dates and zones changed. Day starts on this PC (Europe/Kyiv, 2020–2030, hours 0, 3, 4, 12) are the same as before, except 04:00 on the day the clock goes back: the day now starts when the clock shows 04:00, not an hour earlier.
  *Held back:* `tauri-plugin-autostart` 2.5.1 (2.7 writes the Run key differently: look at it in F.1.2), `jscpd` 5.4.3 (5.4.4 reports four more copies), TypeScript 6. `cargo audit` still names `zbus_names` and `zvariant`: Linux only, inside Tauri plugins, not in the Windows build.
- [x] **R.19.3 Close the refactor.** S. `TARGET-ARCHITECTURE.md` is merged into `ARCHITECTURE.md` (with its "seams for later") and removed. `AUDIT.md` gets a final state per finding.
  *Baseline:* none.
  *Done when:* only the allowed `expect` is left in the baseline; every finding is closed, belongs to a later task or is "won't fix"; all tests green, `check:all` passes.
- [x] **D.2 Guide against the final code** (owner, Dec 13; docs only). Check every page of the guide and every ADR against the code after steps 5–8, update what they changed, replace the "Planned" boxes and the Planned pages of what is built by then, fill the gaps.
  *Baseline:* none.
  *Done when:* no "Planned" box is left for anything that is built; `pnpm docs:build` passes, also its check of quoted code; every module and new seam has a page or an ADR.

Then the owner reads the guide (no task).

- [x] **R.19.4 Release 0.5.2** (owner, Dec 13). Per `docs/RELEASE.md`. **Before installing it, 0.5.0 and the new code run next to each other for some hours as test copies, prod untouched, and their totals are compared** (moved from R.14.5; owner, Dec 22). Done Dec 23; results: `docs/RELEASE.md`. The full `pnpm perf run` was done after the install (`docs/PERF.md`).
  *Baseline:* none.
  *Done when:* the checklist is reported point by point; every module can be switched off and on in the installed app.

## Testing (after release 0.5.2)

- [x] **T.1 Test plan and long runs** (owner request, Dec 13). In four steps:
  - [x] **T.1.1 Test plan and checklist.** `docs/TESTING.md`: the test plan derived from the guide, and a manual checklist for the owner per feature, grouped so that it can be done in parts, each item with its expected result.
  - [x] **T.1.2 Coverage.** A coverage report for Rust and the interface, and its gaps filled. `docs/QUALITY.md`, Coverage: tests added for the connection of the extension and for the interface parts that decide something; the rest is the edge to Windows and Tauri.
  - [x] **T.1.3 Edge cases:** sleep, clock change, a damaged or full database, hundreds of tabs, many profiles, module switches at random moments. Each has a test (`docs/TESTING.md`, Edge cases); added: full disk while running, hundreds of tabs, many profiles. One finding: F.1.5.
  - [x] **T.1.4 Long runs** of several hours with a game, video, tab and app switches, sleep and lock; memory and CPU go into `docs/PERF.md` next to the numbers of R.15.1 (P9).
    **Done Dec 24:** about 11 h on 0.5.4 (`docs/PERF.md`): budgets met, no overlaps or holes. No gamepad in it; that stays in the checklist (A10). Found: F.1.13.

  *Done when:* each edge case has a test or a recorded manual run; the numbers are compared with the budgets in SPEC §0; every problem found is listed for F.1.
- [x] **F.1 Fixes from the tests.** Split into tasks once the results of T.1 and of the owner's checklist are there. Found by the owner before T.1 (0.5.1, Dec 19):
  - [x] **F.1.1 Live seconds in every row of Detailed.** Today only browser pages with a URL tick each second (§9.9 `pages`). The row in front of an incognito tab (time only, no URL) and an app's window title (e.g. Notepad) move only with the 10 s flush, by 10–11 s. Every row of Detailed that is in front ticks each second, as the totals do: pages without a URL and window titles get live time too, privacy-filtered as `now` is (no title of alias or private time). Update §9.2 and §9.9.
    **Done Dec 25:** live time per row in every block and per page and window title below it (§9.9 `rows`, `children`).
    *Done when:* tests that the live lists hold the incognito row and the title in front; **manual check:** an incognito tab and Notepad in Detailed tick each second.
  - [x] **F.1.2 Start with Windows is lost on upgrade.** The owner had it on; after installing a newer release it was off. Find the cause first (suspected: the old version's uninstaller, which the NSIS installer runs on an upgrade, removes the HKCU Run value) and write it into §9.11. Then keep the choice across upgrades, e.g. by remembering it in a setting and restoring the Run value on the first start after an upgrade, as long as the user did not switch it off. A new install still turns it on (4.14).
    **Done Dec 23,** checked by the owner on prod. Cause as suspected: the default "Uninstall before installing" runs the old uninstaller without `/UPDATE`, which deletes the Run value. The fix is in the installer (`nsis/hooks.nsh`), not a setting, so it already works from 0.5.1; `pnpm release:check` tests it (on / off).
    *Done when:* a test of the decision (new install / upgrade with it on / upgrade with it off); **manual check:** with it on, install the next release over it, and it is still on after a sign-out.
  - [x] **F.1.3 Dev database left at a schema that no code has.** On Dec 13 a guide recipe (D.1.3) ran a migration 004 against the dev database and was undone, so dev refuses to start ("schema version 4 is newer than supported version 3"). Restore the dev database (backup or `pnpm db:copy-prod`, the owner chooses), and make the recipes that add a migration end with putting the dev database back.
    *Done when:* `pnpm tauri dev` starts; the recipe says how to undo its migration.
  - [x] **F.1.4 The row in front goes back in time in Detailed.** Found by the owner on Dec 23, a screen recording (also in prod 0.5.1, so not from R.16). In the Apps block, the row with the NOW pill moves 16 min 51 s → 56 s → 51 s → 17 min 17 s → 27 s → 19 s, while the block's total above it ticks evenly. A stored row may only grow. Find the cause first (suspected: results of the 10 s re-queries of `DetailedList` that arrive late or in another order, or a different settled point per query) and write it into §9.9; then fix it with F.1.1, which touches the same lists.
    **Done Dec 25.** Cause: rows without live time showed stored time only, up to the settled point, which moves back to the start of the pending time after 10 s without input; answers out of order were already dropped. Fixed with F.1.1: every row adds its live time. §9.9.
    *Done when:* a test with two re-queries answered in the wrong order and one with a moved settled point (the shown value never goes down); **manual check:** stay one minute in one app: its row only grows.
  - [x] **F.1.5 Say in the app when nothing is being recorded** (T.1.3, B7; owner, Dec 24: do it after 0.5.3). Two known causes: the database can't be written (full disk), and the clock is behind the time already stored. The dashboard and the tray say what happened; where the app can do something about it, they offer the choices (for the clock e.g. record again now, moving or dropping the rows that lie ahead), else the message alone.
    *Done when:* a test of when the warning shows and goes.
    **Done Dec 25** (SPEC §2.3): a notice on the dashboard and in the tray tooltip; for a clock behind, *Record again now* removes the rows ahead after a backup. Moving them back was left out: without knowing the jump there is no right place for them.
  - [x] **F.1.6 Errors on the dashboard after starting paused** (owner, T.1 checklist B6, Dec 24). Started with "Pause until resumed", every card showed `invalid args untilMs`: nothing was written yet, so `settled_ms` was the lowest number there is. It is now the moment tracking began.
  - [x] **F.1.7 Recording stops after the clock is set ahead and back** (owner, T.1 checklist B7, Dec 24). An hour ahead by hand, 2 minutes, then back: nothing was recorded until the clock passed the rows made meanwhile. Those rows now move back to when they happened (SPEC §2.3).
  - [x] **F.1.10 A restart while the clock is behind stored time can overlap** (found with F.1.7). The limit "nothing before stored time" lives only in memory, so an app restarted after a backward jump writes over time already stored. Owner to decide: it matters only after a clock was wrong for long.
    **Done Dec 25:** the end of stored time is read at the start. Decided without the owner (they asked to finish F): safer than overlapping rows, and F.1.5 says so and offers the way out.
    *Done when:* a test of a restart behind stored time.
  - [x] **F.1.8 The overlay shows a window title bar** (owner, T.1 checklist E2/E3). A pale strip with the app icon or the minimize, maximize and close buttons showed around the panels, in Move mode and after it. The window library leaves the caption style on, and Windows painted it. The overlay windows now ignore the frame painting messages (`tracker-win::never_paint_frame`). Not reproduced in dev. Still there in 0.5.3 in the separate layout, on dragging (owner, Dec 24): the windows now lose the caption style itself. Checked by the owner in dev.
  - [x] **F.1.9 The overlay stays off screen when its monitor is disconnected** (owner, T.1 checklist E6). It came to the main monitor only after switching it off and on. Outside Move mode each tick now compares where the window really is, not only what was last set. Not enough in 0.5.3 (owner, Dec 24, cable pulled): the panels are now closed and made anew when the monitors change, as switching the overlay off and on did. Checked by the owner in dev.
  - [x] **F.1.11 Release 0.5.3** (owner, Dec 24): the fixes F.1.6–F.1.9.
  - [x] **F.1.12 Release 0.5.4** (owner, Dec 24): the two overlay fixes of F.1.8 and F.1.9.
  - [x] **F.1.13 CPU with the windows open** (T.1.4). **Done Dec 25:** not a problem: the 0.3–0.5 % it was compared with is the app process alone, not the whole tree (`docs/PERF.md`, Long run). Fixed: `pnpm longrun` showed a negative CPU when a child process ended between two samples.
    *Done when:* the cause is in `docs/PERF.md`; a test that the sum never goes negative.
  - [x] **F.1.14 Fewer rows below an app or site** (owner, Dec 25: Notepad puts a note's first line into its title, so every edit is a row). In Detailed: a mark of unsaved changes (`*`, `●`) makes no row of its own; two or more pages or titles under 10 s are folded into "Other (N)"; *Show as one row* keeps an app or site without its list (and brings it back). Only what is shown changes, never what is recorded. §9.2.
    *Done when:* tests of the mark, the folding and the switch; **manual check** (TESTING.md D8).
  - [x] **F.1.15 The overlay takes 1.5–2 s to appear** (owner, Dec 25). The content sent while the new window's page loaded was lost, so it came at the next 1 s tick; the page now says when it listens (`overlay_ready`). Dev build, to the content: 1.1 → 0.19 s with the dashboard open; about 0.35 s with it closed.
    *Done when:* the cause is found and the time measured before and after.
- [x] **F.2 TypeScript 7** (owner, Dec 23; L4). S or M, after F.1. Move from 6.0 to 7: first check that the tools that use TypeScript (`typescript-eslint`, `knip`, Vite) work with it; if one doesn't, record what is missing here and stay on 6.
  *Done when:* `check:all` passes on TypeScript 7, or the blocker is written here.
  **Blocked, stays on 6.0** (checked Dec 25; the *done when* is met by writing it here):
  - `typescript-eslint` 8.77.0, also its canary 8.77.1-alpha.14, takes `typescript >=4.8.4 <6.1.0`, so type-aware lint would be lost.
  - The `typescript` 7.1.2 package no longer has the old compiler API (its main export gives only the version), which `scripts/quality/ts-shape.mjs` uses for the size limits.
  - Check again when `typescript-eslint` takes 7; then `ts-shape.mjs` moves to the new API too.

## Design sessions (before phase 6)

Docs only, no code. In this order.

- [x] **7.0 Categories design session** (owner request after 4.7; §5.3, §9.5; docs only, no code). Categories must be deeply customizable: own categories and sub-categories, drag and drop of apps / sites / pages into a category (which creates a rule), possibly tags alongside the one category, custom groups. Write the options into the spec first (data model, rule creation from drag and drop, tags vs. one category, groups, effect on stats, overlay D and reports, and what happens to time recorded while categories are off), each with pros and cons; no code. The owner decides before 7.1 starts.
  *Done when:* §5.3 / §9.5 list the options and the owner's decision is recorded here; 7.1–7.4 and 7.12 updated to match.

  **Decisions so far (owner, Dec 17)**, from a talk ahead of the session. They are decided: the session does not weigh them again unless the owner asks, and writes options with pros and cons only for what is still open (below). They replace the parts of the task text above that they answer (tags, groups, time while the module is off):
  - **Category per activity, not per segment.** A category is resolved once for each distinct activity (app, URL with its genre, title) and kept in a small table; segments carry no rule result, only a manual category for a single fix, which wins. A changed rule recomputes that table only, so a preview of the change (old → new, in time) and undo are cheap, and time recorded while the module was off gets its categories once the module is on again (question 6 of `categories-options.md` falls away).
  - **History follows the current rules.** A changed rule changes old reports too; only manual fixes keep history as it was. Accepted: categories should mean the same on every day.
  - **Dimensions.** MVP: one category per segment (a tree) and a productivity level. Projects, tags and saved filters are not built for now (Projects still undecided), but the model must not block adding them later: a project is one more column in the activity table and one more action of a rule.
  - **Productivity** is its own dimension, no longer the category's fixed `rating`: a category gives a default, a rule can override it. Five fixed levels in a fixed order (Focus work, Other work, Neutral, Personal, Distracting); the user can rename them (and perhaps change their colors), not add or remove them.
  - **Rules (MVP).** One condition (app / domain / URL prefix / genre / title) plus an optional "title contains"; ALL / ANY / NONE groups later. One rule may set several things at once (category and productivity; a project later). The narrower rule wins (as in §5.3 today), plus a "move this rule up" for a conflict instead of a numeric priority. No time or weekday conditions. A system rule "app kind = game → Games", which the user's rules beat.
  - **Manual work.** Dragging a site makes a rule for the domain with its subdomains, dragging a page one for the exact URL; a short dialog after the drop lets the user change that. An Uncategorized list sorted by time, with "Leave without category" (time is still recorded; the item only leaves the list; not called "Ignore", which is a privacy level in 6.0).
  - ~~**Deleting a category** archives it by default (old reports keep its name and color); real deletion is a separate action that asks where the time and the children go.~~ Replaced on Dec 19: no archive (below).
  - **Screens.** The dashboard share shows categories only (a parent includes its children); productivity is a block of its own; overlay D shows the top categories; the weekly report shows categories.
  - **Privacy (with 6.0).** The rule test box shows no Hidden titles or URLs without the PIN; alias segments keep the alias's category.
  **Session results (Dec 18).** §5.3, §9.5 and the store spec (§5) now hold the details. Owner decisions:
  - **Background layers** have categories but are not added to the category share: the share and the productivity block count used time of the `main` layer and always add up to 100 % (§5.3.7).
  - **No manual fixes** (Dec 19, changes the Dec 17 decision): no category is set on single segments by hand; categories come from rules and aliases only, and the timeline makes rules (§5.3.4). An idea in `docs/IDEAS.md`. (Before that, Dec 18: a fix would cover whole segments and take its category's productivity.)
  - **No "Leave without category"** (changes the Dec 17 decision): an item stays in Uncategorized until a rule moves it (§5.3.6).
  - **No archive** (Dec 19, changes the Dec 17 decision): categories stay light. To rework the tree the user makes new categories and moves time into them. Delete asks only where the time goes; the children move one level up (§5.3.5).
  - **Deleting a category** with "without category": its rules are deleted and the other rules decide that time again; with "to another category", its rules move there (§5.3.5).
  - **Seed tree** as in §5.3.8; Games default Personal.

  Technical choices of the session (the owner may revisit them):
  - **Activity key** = app, site, URL, title, in a table `activities` that holds only the key, created in 6.1 and shared by Hidden and categories. Each keeps its result in a table of its own: `hidden_activities` (privacy, 6.1), `activity_categories` (7.1.1), so neither module owns the other's data. Segments get `activity_id`. The genre is not in the key (§5.3.1).
  - **Tables:** `categories` and `category_rules` are rebuilt (empty in every release); `rating` becomes `default_productivity`; `segments.category_id` and `category_manual` stay unused (§5).
  - **Rule order:** `rank` (set by "Move this rule up"), then the narrower condition, then the lower id. A rule's productivity counts only if it is at least as narrow as the category's rule (§5.3.2).
  - **Preview** in memory, nothing written; **undo** restores one of the last 20 rule sets and recomputes (§5.3.3).
  - **Budget:** 50,000 activities against 200 rules recomputed under 1 s, each write transaction under 50 ms (§5.3.3; into `docs/PERF.md` by 7.1.3).
  - **Tasks (owner, Dec 18).** 7.1 and 7.2 are redrafted from these decisions as steps 7.1.1–7.1.4 and 7.2.1–7.2.3 (7.2.4 came on Dec 22); 7.3, 7.4, 7.7, 7.10 and 7.12 are adjusted. The session confirmed them with the changes below the list of decisions.
- [x] **6.0 Privacy design session** (owner request after R.1; like 7.0: docs only, no code; before 6.1). Levels per rule: **Normal** / **Hidden** (stored, shown only with the PIN) / **Alias** / **Ignore**. An incognito setting: not tracked / time only / full. More decisions:
  - **Browser titles without the extension** (owner, after R.0). Since R.0.2 a Chromium window's title is never stored unless the extension confirms its tab. Keep it so, or let the owner allow titles?
  - **Firefox private windows** (owner, after R.0). To the app Firefox is an ordinary app until 8.11, so its window titles are stored, those of private windows too. Store no Firefox titles, recognize private windows, or leave it?
  - **Private mode while the privacy module is off** (R.9). Already decided: with the module off, existing rules keep working, and a rule stops only when it is deleted, with the PIN. So there is no "rule off" switch. Proposed for private mode: it keeps running, and its switch in the tray stays visible until it ends.
  - **Who sees Hidden names after the PIN** (R.9): only the dashboard, or also the overlay and tray?

  **Owner decisions (Dec 18)**, from a review of phase 6. §6 (`docs/spec/privacy.md`) and the store spec now say this:
  - **Rule patterns are not encrypted** for now: no DPAPI. A copied database shows what stands behind an alias; the PIN guards the rules in the app only. 6.1 shrinks to the salt and the hash (the salt lives in `salt.bin`, below). The question of an unreadable rule (6.2) falls away. Encrypted rules are an idea for later in `docs/IDEAS.md`, not planned.
  - **Privacy is always on**: no module switch. R.15.7 is dropped and §6.7 rewritten, and so does the question of private mode while the module is off.
  - **The PIN stays optional**: without one, everything is open and the app suggests setting one (§6.5 as written).
  - **Forgotten PIN:** "Reset PIN" removes the PIN together with all privacy rules; Hidden data loses its real names and keeps its time, as its alias or "Private time"; from then on everything is recorded as usual, since no rules are left. Alias segments stay as they are: they hold no real names. No email or other online recovery (no network). Resetting through an authenticator app is an idea for later in `docs/IDEAS.md`.
  - **Hidden level: yes.** Stored in full, shown without the PIN under the rule's alias name if it has one, else as "Private time"; the real names only after the PIN. A new Hidden rule also hides past matching data (it is there). After the PIN, real names show **only in the dashboard**; overlay and tray always show the alias or "Private time".
  - **Incognito setting:** "not tracked" or "time only" (the default, as today). No "full" choice.
  - **Browser titles without the extension:** never stored, as since R.0.2.
  - **Firefox:** no Firefox window titles are stored until 8.11 (the owner does not use Firefox, so no early fix).
  - **Precedence of rule types stays fixed:** `url` > `domain` > `title` > `app`, and at equal rank the more private level wins (`ignore` > `alias` > `hidden`). Instead of a setting, the rule form gets a test box, as in 7.2.2: type an address or a window title and see which rule wins and which others match. A configurable order is an idea for later in `docs/IDEAS.md`.
  - **Past data of a new Alias or Ignore rule is converted, not deleted:** names are cleared, the time stays (as the alias, or as "Private time" when the rule records duration).
  - **Blacklist** is not a thing of its own: it is the list of `app` → Ignore rules, shown apart on the privacy screen.
  - **Quick add** in the extension shows the existing alias names without the PIN.


  **Technical choices of the session** (Dec 18; the owner may revisit them):
  - Hidden is not a mark on segments: it is resolved per distinct activity into a small table `hidden_activities`, recomputed when a Hidden rule changes. That is what lets a new rule hide past data and a deleted one show it again. Session 7.0 then chose the shared table `activities` (below).
  - `privacy_rules` is rebuilt (it has no rows yet): plain `pattern`, level `hidden`, an optional alias as the cover name of a Hidden rule.
  - `salt.bin` stays outside the database, unencrypted. A lost salt is replaced; old hashes still group among themselves.
  - Past data of an Ignore rule becomes "Private time" even without `record_duration`, so past totals do not change. Quick add converts no past data; the rules page does.
  - Private mode covers the background layers too ("everything now = Private time").
  - The settings key `blacklist.apps` is dropped; `privacy.incognito` is added.

  Options considered, in short: encrypted rules (DPAPI, key under the PIN, recovery code) → `docs/IDEAS.md`; a privacy module switch → dropped; email recovery of the PIN → impossible without network; a configurable precedence → `docs/IDEAS.md`; tracking incognito in full → dropped.
  *Done when:* §6 lists the options, the owner's decision is recorded here, and 6.1–6.7 are updated to match.
- [x] **D.3 Open questions of the Planned pages** (owner, Dec 19; docs only). Each question the guide's Planned pages listed was decided or marked as later:
  - **Timeline (7.3):** dragging pans; Shift + drag zooms into a range (§9.3).
  - **Focus sessions (7.5):** any AFK segment ends one; the 2 min gap is gone (§8).
  - **Weekly report (7.7):** older weeks with ◀ ▶; the notification can be switched off; the week starts on Monday at `day_start_hour`, which gets a control in Settings (§9.4, §9.7).
  - **Settings (P.3):** controls by hand, limits and defaults from the settings table (technical choice; the owner may revisit it). The list is agreed before P.3.
  - **Trust synthetic input (7.11):** first find out how an app can be recognized; then the list, or the switch only.
  - **Music video (7.10):** a visible one stays Watching.
  - **Later, on purpose:** the grid and plugins (after R.16–R.18), which after-MVP items and in what order, the encryption key (phase 8), Projects (7.0), the looks (DS.1).
  *Done when:* the spec, the tasks and the Planned pages say this, and no Planned page lists an open question without a home.
- [x] **DS.1 Page design session** (owner request, Dec 13; format and order owner, Dec 19): the design of the pages, after 7.0 and 6.0 have decided what they show. Docs only, no app code. The owner wants to **see and click** every screen before it is coded:
  - **A clickable prototype** in `docs/design/` (plain HTML/CSS/JS, opens offline in a browser, no network, no CDN; version 1 uses the app's `tokens.css`, versions 2 and 3 bring their own tokens): a working left menu across all screens, invented but realistic data (a day with an editor, YouTube, a game, AFK and background music), and an empty-database state.
  - **Three complete designs** (owner, Dec 19, replaces "variants per screen, in rounds"): three versions of the whole app, each with every screen: dashboard (Compact / Intermediate / Detailed, the state filter of 7.5), timeline (7.3; and the idea "the day as a list"), categories (7.2), privacy and PIN (6.4–6.6), weekly report (7.7), settings and the date picker (P.3, P.5), overlay widget D and the tray widget (7.12, 7.8), light and dark theme (P.2). **Version 1** is today's app finished as the documents describe it; **versions 2 and 3** are really different directions, unlike version 1 and each other (layout and navigation may change too). One version at a time; the owner looks at each before the next. The owner picks one or combines parts, then it is refined.
  - **Less generic look:** with the owner's design plugins (frontend-design for the direction, Design for critique and accessibility) if they are installed; each version is critiqued before the owner sees it.
  *Done when:* the owner clicked through and approved a chosen design for every screen; the rules are in `docs/DESIGN.md` and SPEC §9; the UI tasks of phases 6, 7 and P.* point at their mockup.
  - [x] **Version 1 · Classic** (Dec 19): `docs/design/ds1/v1/` (hub `docs/design/ds1/index.html`, notes `docs/design/ds1/README.md`), all screens with shared invented data in `docs/design/ds1/shared/`, light theme and the new level and category color tokens proposed in `v1/theme.css`. Checked by hand in the browser; the plugin critique is still open. The round-1 dashboard variants (A Strip, B Ledger, C Dial) were dropped (owner).
  - [x] **Version 1, owner's changes** (Dec 22): the timeline tooltip no longer stays behind; focus, switching and the heatmap follow the range and say what they show; the range Custom; Categories in Overview and Edit; the search in the history in both rule dialogs. Spec §6, §8, §9.1, §9.2, §9.5, §9.6 and tasks 6.5, 7.2, 7.5, P.5 follow.
  - [x] **Version 2: Ledger** (`docs/design/ds1/v2/`). Version 1 is accepted (owner, Dec 22). The owner chose the first round's "Ledger" over six new sketches (`directions/`), as a full site and easier to read: a named day rail, one strong number per section, the timeline as a day book.
  - [x] Owner's first look at version 2 (Dec 22): lighter, the main thing at once, clear edges of sections, a short guide for newcomers; then the edges of sections as IntelliJ's "islands", a left column that stands still, and in the end panes with lines and a highlight under the mouse, as in the Claude app; in Detailed the background section lists what played, in order.
  - [x] The owner looks at version 2 again (Dec 22): it stays, maybe as the main one.
  - [x] The calm look is the base of both designs (owner, Dec 22): icons and site colors are back, version 1 has the same look and the points agreed for version 2, Settings → General → Look chooses Classic or Ledger, and the calm mode only hides extras (donut, explanations).
  - [x] **Approved** (owner, Dec 22): both designs stay as they are; a new user starts with Ledger and the calm mode on. Rules in `docs/DESIGN.md` ("The new look") and §9.1–9.3; the tasks name their mockup.
  - Version 3 was dropped (owner, Dec 22).

## The new look (after the refactor and F.1, before phase 6)

DS.1 designed the whole app, but phases 6, 7 and P.* build only what is new. This group brings what exists (shell, dashboard, settings) to the approved design, so that the new screens have it to stand on. Rules: `docs/DESIGN.md`, "The new look". **Mockups** here and below: `docs/design/ds1/index.html`; a task names the screen, as in `#dashboard`.

- [x] **DS.2 Build the new look** (its place in the order: owner, Dec 22). One commit per step:
  - [x] **DS.2.1 Tokens, panes, rows** (`#dashboard`, `#settings`). New values and tokens in `tokens.css`; cards become sections with lines; type sizes and weights, hover, buttons, rows with a thin bar, the quiet Now row. Looks only: no query or command changes. Popup and overlay keep their looks.
    *Done when:* the UI tests pass; contrast is checked as in R.17.8; `docs/DESIGN.md` describes the code again; **manual check:** dashboard and Settings next to the mockup. The new values live under `:root[data-window="main"]`, so the popup and overlay keep theirs. Owner's look: done (Dec 25).
  - [x] **DS.2.2 Dashboard parts** (`#dashboard`). The summary as a table with "Most of it", the top 3 in every block, the background in the Now bar, "How to read this page", seconds off by default for a new install (§9.1, §9.2).
    *Done when:* component tests for each part; a test that a saved `dashboard.show_seconds` survives the upgrade; the sums still add up. A database that exists keeps seconds on unless switched off; only a new one starts without. The Now bar's background needed a new live field (`playing`). Owner's look: done (Dec 25).
  - [x] **DS.2.3 Ledger beside Classic** (`#dashboard`). `ui.layout` in the settings table; the rail of a day from a query of its own (stretches, tested) and the list of days for longer ranges; header and left column stand still. Both layouts place the same components.
    *Done when:* tests for the stretches (joining under 30 min, breaks, Private time) and that both layouts show the same totals; **manual check:** both at 800, 1100, 1600 and 2560 px ("Window sizes" in `docs/DESIGN.md`), and on an empty database. New commands `stats_rail` and `stats_days`. Checked in headless Chrome with invented data; a day with nothing recorded shows an empty rail (the mockup shows the Classic strip there). Owner's look: done (Dec 25).
  - [x] **DS.2.4 Look in Settings** (`#settings`). The choice of design and the calm mode (`ui.calm`); the theme row comes with P.2.
    *Done when:* store tests for both keys and their defaults; the choice holds over a restart; the calm mode removes no time that is not shown elsewhere. Today it hides the short explanations and the rail's connector lines; the chart of categories joins it when categories exist. Owner's look: done (Dec 25).
  - [x] **DS.2.5 Owner's first look** (Dec 25, on dev). No scroll bar beside the day rail (notes for the longest stretches that fit); "How to read this page" is gone, with `ui.guide`; **Classic with the calm mode off is the default** (replaces DS.1's Ledger and calm); the overlay says "At the PC today" like the dashboard; the Now bar wraps as a whole: what plays goes under the front line, from the left.
    *Done when:* tests for the notes that fit and the new defaults; screenshots.

## Phase 6: Privacy: ignore, aliases with hashes, PIN

Checked against the new architecture in R.9. It starts after the design sessions. For all its tasks: rules live in the privacy gate of `tracker-engine`, Win32 calls in `tracker-win`. Commands are async, in a file of their own, and allowed only for the dashboard window (R.14.4).

- [x] **6.1 Salt, hash and the privacy tables.** `salt.bin` creation (32 random bytes, outside the DB, not encrypted, §6.4); hash `sha256(salt ‖ addr)` as hex. The migration that rebuilds `privacy_rules` (plain pattern, level `hidden`), adds the shared key table `activities` with `segments.activity_id` (filled for existing segments) and `hidden_activities` (§5, §5.3.1).
  *Done when:* tests: a stable hash for the same salt/input, different hashes for different salts, the salt is created once and then reused, a missing salt is replaced; migration tests from the oldest supported database and from the last release.
  **Done Dec 25:** migration 004; `salt.bin` is made when the tracker first reads its settings (6.3). From now 0.5.4 cannot open a migrated database.
- [x] **6.2 Rule engine.** Matching (`url`/`domain` with wildcard/`title`/`app`), fixed precedence, and at equal rank `ignore` > `alias` > `hidden`, as a pure function in the privacy gate: `Draft` → `Cleared`, implementing the §6.3 table. The result also names the winning rule and the other rules that matched, for the test box (§6.2).
  *Done when:* a table-driven test covers every row of §6.3, every precedence case, and the list of other matches.
  **Done Dec 25:** rules and matching in `tracker_base::privacy` (the store and the test box need them too), what each level keeps in the engine gate. Equal rank also means an equally long domain.
- [x] **6.3 Rules in use.** The gate already stands before storage (R.12.4), so this connects it: rules arrive with the `Config` (R.13.2) and work from the next sample, in all layers; the `privacy.incognito` setting; no Firefox window titles (§6.6). Hidden: `hidden_activities` is recomputed when a Hidden rule changes; the collector finds or creates each segment's activity; and the one definition of counted time (R.14.2) gives Hidden activities their cover name (alias or "Private time") unless the dashboard is unlocked. "Also apply to past data" converts past segments of a new Alias or Ignore rule (§6.3). **Logs (O7, T6):** the sampler logs exe names before any rule is applied; it logs them no more, or only after the gate.
  *Done when:* tests assert that no title, URL or app of an ignored/aliased target reaches the writer, in all layers; Hidden time shows its cover name in the live snapshot, tray, popup, overlay and the locked dashboard, and the real names only in the unlocked dashboard; a new Hidden rule hides past data and deleting it shows it again; converting past data keeps the totals of each day; `not_tracked` stores no incognito segment; no Firefox title is stored; a scripted run finds no test title, URL or hidden app in the log output.
  **Done Dec 25.** "Apply to past data" has no button yet (6.5). The dashboard shows Hidden names until a PIN is set (6.4). The synthetic-input and elevated-window log lines lost their exe names.

- [x] **6.4 PIN.** Argon2id set/verify, unlock session (5 min / window close), throttling with persisted lockout, 🔒 checks on commands, "Reset PIN" (§6.5: removes the PIN and all rules, Hidden time keeps its time under its cover name). The general `settings_set` must refuse the PIN keys (R.13.1). *Mockup:* `#privacy`.
  *Done when:* tests cover the lockout doubling, that locked commands return `PinRequired`, that no other command can change or remove the PIN, that the overlay window can't call any of them, and that a reset removes every rule and real name of Hidden time while each day's totals stay the same.
  **Done Dec 25.** The commands and the lock; the PIN dialog and its screen are 6.5.

- [x] **6.5 Privacy screen.** Rules (with the test box)/aliases/apps never recorded/incognito/PIN UI per §9.6, "Also apply to past data", the neutral-alias hint, threat-model text, the search in the history in the add-rule form (of 7.2.2 if that is built first; §9.5). A UI module with a manifest (R.17.2). *Mockup:* `#privacy`.
  *Done when:* **manual check:** alias `reddit.com` → "Reading"; browse Reddit; the dashboard shows "Reading" only; `sqlite3` shows no reddit title/URL rows created after the rule. A Hidden rule for a site shows its cover name until the PIN is entered. (Categories for aliases come with 7.2.)
  **Done Dec 25.** The manual check is the owner's; tests cover the screen, the rules and the conversion. The private mode switch of the mockup comes with 6.6.
- [x] **6.6 Quick add + private mode.** Extension "Hide this site" (Ignore/Alias…, alias list via `get_aliases`; the messages exist already, D6), tray "Hide current app", private mode toggle (🔒 to turn off early), main and background layers. The button's fixed text "coming in 0.6" goes away (U5). *Mockup:* `#tray`, `#privacy`.
  *Done when:* **manual check:** hide a site from the popup, and the next visit to it records nothing; private mode records only "Private time", also for music in the background.
  **Done Dec 25.** The manual check is the owner's. The popup hides the tab's exact host.
- [x] **6.6.1 The owner's check of phase 6** (Dec 25): "Hide this site" hides the whole site with its subdomains; it and "Hide current app" let the user choose whether past data goes too; "Hide current app" named the wrong app while private mode was on (it read the recorded history, now it asks Windows); the guide describes privacy as built.
  *Done when:* tests for the site rule and the messages; **manual check:** hide a site with its past data and it is gone from past days; in private mode "Hide current app…" still names the app in front.
- [x] **6.6.2 Time back from an alias** (the owner, Dec 26): deleting an Alias rule of a site or address can give its past time back to the site.
  *Done when:* a test converts and gives back; **manual check:** delete such a rule with the switch on, and past days show the site again.
- [x] **6.6.3 "Hide this site" is the app's rule window** (the owner, Dec 26): the popup's own form is gone; its button opens the dashboard on Privacy with "Add rule" for the site, or the edit window of the rule the site is under (delete and time back from there).
  *Done when:* tests of the request and the screen; **manual check:** from the popup add an alias, press the button again, change or delete it.
- [x] **6.7.1 No real data in the repo** (the owner, Dec 26): a rule in `CLAUDE.md`, after a site from the dev database got into a test.
- [x] **6.7 Release 0.6.0** (added in R.9: phases 3–5 ended with one). Per `docs/RELEASE.md`.
  *Done when:* the checklist is reported point by point; the totals of past days are the same before and after the upgrade.

## Phase 7: Categories, timeline, detailed and intermediate modes, weekly report

Checked against the new architecture in R.9. It starts after phase 6; its design session 7.0 comes before phase 6. Categories and reports are modules with a crate each, a switch, and their own UI folder with a manifest; switched off, their data is kept and not shown. All numbers read the one definition of counted time, so hidden time stays hidden in them.

- [x] **7.1 Categories core** (redrafted Dec 18 from the decisions under 7.0, confirmed by the session; §5.3). Crate `tracker-categories`, no UI. A category is resolved once per distinct activity and kept in its own table, not written into every segment (7.0). One commit per step:
  - [x] **7.1.1 Data model and migration.** The categories migration of §5: `activity_categories` (on the key table of 6.1); the category tree; five fixed productivity levels with labels the user can rename; rules whose actions set a category and/or a productivity, with `rank`; the undo table. Seed categories and rules (§5.3.8). Projects, tags and saved filters are not built, but nothing here blocks them (7.0).
    *Done when:* migration tests from the oldest supported database and from the last release keep all data; an empty database gets the seed categories and rules.
  - [x] **7.1.2 Rule resolution.** A pure function from an activity and the rules to a result, by the order of §5.3.2: `rank`, then the narrower condition (with "title contains" narrower still), then the lower id; the productivity rule counts only if it is at least as narrow as the category's rule, else the category's default; the seed rule "app kind = game → Games" loses to the user's rules. The result names the winning rule and the other rules that matched.
    *Done when:* tests for each conflict above, the two productivity examples of §5.3.2, plus no match → Uncategorized (Neutral).
  - [x] **7.1.3 Activity classification.** A new activity is classified once, from the stored names when categories are next read (so only what the privacy gate stored), and an alias gives the alias's category. A changed rule recomputes `activity_categories`; before it is applied, a preview gives the change in time (old → new); undo restores one of the last 20 rule sets and recomputes. A late or changed genre recomputes that URL's activities. With the module off nothing is written; switched on again, the activities recorded meanwhile are classified.
    *Done when:* tests for each sentence above; an ignored app's category is never stored; recomputing 50,000 activities against 200 rules takes under 1 s with no write transaction over 50 ms (§5.3.3, written into `docs/PERF.md`), and does not block the collector; the module's switch is in the property test of R.15.6.
  - [x] **7.1.4 Statistics queries.** Time by category (a parent includes its children, counted once), by productivity level, an Uncategorized row and a Private time row; used time of the `main` layer only (§5.3.7). All read the one definition of counted time.
    *Done when:* query tests on a fixture, also with deleted categories and alias time.
- [x] **7.2 Categories screen** (redrafted Dec 18, confirmed by 7.0; §9.5). One commit per step: *Mockup:* `#categories`.
  - [x] **7.2.1 Tree.** Add, rename, move (drag), color, default productivity; rename the productivity levels. Delete asks where the time goes (another category, or none) with the preview of 7.1.3; the children move one level up (§5.3.5). No archive. The privacy screen gets the category of an alias.
    *Done when:* **manual check:** deleting a parent moves its children up, asks where its time goes, and shows the preview.
  - [x] **7.2.2 Rules.** Rule list and editor; a test box that shows the winning rule and the other matches, with Hidden titles and URLs only after the PIN; a preview of the change before a rule is saved, and undo. The search in the recorded history that fills in the rule, and what the pattern covers now (owner, Dec 22, §9.5).
    *Done when:* a test that the test box shows nothing Hidden without the PIN; **manual check:** adding `title: Jira → Work` shows the preview, then moves today's Jira time to Work, and undo moves it back.
  - [x] **7.2.3 Uncategorized list and drag and drop.** Uncategorized activities sorted by time, quick and bulk assignment (each makes a rule). No "Leave without category" (7.0). Dragging a site onto a category makes a rule for the domain with its subdomains, a page one for the exact URL, an app one for the app; a short dialog after the drop lets the user change it.
    *Done when:* **manual check:** assign three items at once; drag `youtube.com` and a single video and check the rules the dialog proposes.
  - [x] **7.2.4 Overview.** The first part of the screen (owner, Dec 22, §9.5): category cards for the dashboard's range, what is inside each with the rule that put it there, "Move…", "Add an app or site", time per day.
    *Done when:* a test that the entries of a category add up to its time in the category totals (7.1.4); **manual check:** move an app to another category from the overview and see both cards change.
- [x] **7.3 Timeline screen.** Per-layer strips colored by category (by state while categories are off), zoom, tooltip, click a segment → "create a rule" (the dialog of 7.2.3), "hide this" (only with their modules on). No manual category fixes (7.0, §5.3.4). Zoom and navigation (owner request after 3.5.2): drag-select a range to zoom into it, zoom presets (whole day / active hours / 6 h / 1 h), mouse-wheel zoom around the cursor; dragging pans, as does Shift+wheel, and Shift+drag marks a range to zoom into (owner, Dec 19, §9.3); the display smoothing (3.5.2, linear since R.17.4) scales with the zoom, so bars get wider and finer as you zoom in, down to the exact segments. *Mockup:* `#timeline` (Ledger: with the Day book, §9.3).
  *Done when:* **manual check:** a rule made from a segment on the timeline shows its preview and, once saved, recolors that day's strip and updates the dashboard totals.
- [x] **7.4 Intermediate mode.** Top 5 per block; category share donut and a productivity block, both cards of the categories module (queries of 7.1.4). *Mockup:* `#dashboard`, Intermediate.
  *Done when:* switching the level shows the top 5 lists matching the `stats_top` tests; with categories off the donut and the productivity block are gone.
- [x] **7.5 Detailed mode + stats.** Extends the 4.9 Detailed lite view (does not replace it): games → sessions, heatmap, focus sessions, context switches (§8) with SQL/logic tests in `tracker-stats`, each a card with its own query; PIN gate when enabled. Focus sessions go by app while categories are off; any AFK segment ends one (§8, owner Dec 19). The three follow the selected range, as §9.2 says (owner, Dec 22). A state filter (owner, Dec 19): choose Active, Passive or AFK and the lists of Detailed show only the time in that state, so you see what the AFK hours were spent on. In Detailed the background card lists what played (owner, Dec 22; §9.2). *Mockup:* `#dashboard`, Detailed.
  *Done when:* tests for focus sessions, context switches, game sessions and the heatmap pass on fixtures; **manual check:** the Detailed view shows today's game session with played vs AFK.
- [x] **7.6 Per-block levels + click-to-expand.** `ui.block_levels` in the settings table, the "Always show as …" menu, Compact click expands only that block. *Mockup:* `#dashboard`, "⋯" of a block.
  *Done when:* **manual check:** set Games = Detailed, Browser = Compact; this persists across restarts.
- [x] **7.7 Weekly report.** Crate `tracker-reports`, which only reads. Short and detailed versions (§9.4), trends vs the previous week, older weeks with ◀ ▶, the week from Monday at `day_start_hour`; local "report ready" notification that Settings → General can switch off (`report.notify`), and the day start hour on the same page if P.3 has not added it yet (§9.4, owner Dec 19). Categories are optional: with them the report has a category part and a productivity part (7.1.4); without them it leaves both out. *Mockup:* `#reports`.
  *Done when:* report tests on a two-week fixture produce the expected deltas, with and without categories; **manual check:** the report renders for last week.
- [x] **7.8 Tray widget.** Frameless Compact view near the tray, destroyed on close/blur. A window of its own, so it gets its own short command list (R.14.4). *Mockup:* `#tray`.
  *Done when:* **manual check:** the widget opens from the tray and closing it leaves no WebView process.
- [x] **7.9 MVP hardening (R2, R3, O2).** 1 h soak with a game running: RAM, CPU, DB growth recorded in `docs/PERF.md`, next to the numbers of R.15.1; the app starts itself again after a panic (§10; owner, Dec 26: the whole app, not one source thread); at most 10 min of unwritten segments in the `Journal` while writing fails. *State (Dec 26):* the 10 min limit is done and tested; the restart after a panic is built too. *Soak (Dec 30):* 7 h 26 min, over 5 h of it with a game; the budgets are met, the CPU with a game in front is close to its limit (0.43 % of 0.5 %); numbers in `docs/PERF.md`.
  *Done when:* the budgets in SPEC §0 are met and the numbers are written down; tests cover the restart limit and a store that fails for longer than 10 min.
- [x] **7.10 YouTube genre → categories.** §7.6: first verify on the live site where the video category can be read (player data `microformat.playerMicroformatRenderer.category`) and that it updates on in-page navigation; then a MAIN-world + isolated content script on YouTube, `genre` in `tab`/`audible` messages (the field exists already, D6; accepted only for the matching video id), migration with `genres`, `urls.genre_id` and the `genre` rule type, precedence `url_prefix` > `genre` > `domain`, seed rule `Music` → Music, the rule test box shows the stored genre. A visible music video stays Watching (owner, Dec 19); the genre only gives it a category. Privacy: genre stored only with a stored URL, so the gate drops both together. The genre is part of the activity (7.1): a genre that arrives late or changes recomputes that one activity's category. Works only with the browser and categories modules on.
  *Done when:* protocol round-trip tests with and without `genre`; category precedence tests (`genre` beats `domain`, loses to `url_prefix`, no genre → domain rule); a test that an aliased/ignored YouTube URL stores no genre; a late genre does not split the segment and recomputes its activity's category; **manual check:** play a music video and a non-music video on YouTube (also one in a background tab), and the dashboard shows the first under Music and the second under Video.
- [x] **7.11 Trust synthetic input** (review after 3.4). §2.2.1 known limits: a Settings toggle "trust synthetic input" and a per-app exception list (e.g. remote desktop tools, the on-screen keyboard) whose synthetic input counts as activity. Input belongs to the core, so this is a setting, not a module. Default off; the 2.9 diagnostics keep running. **First step: find out** how an excepted app can be recognized, since Windows says only that input is injected, not by whom, and the window in front is not `osk.exe` while it types (e.g. whether the app runs, or the process of the input's target); write the finding into §2.2.1. If there is no reliable way, build the switch only and ask the owner about the list (owner, Dec 19).
  *Done when:* tests that synthetic input keeps an excepted app active, does not for other apps, and does everywhere with the global toggle on; **manual check:** with `osk.exe` excepted, typing on the on-screen keyboard for 4 min keeps the state active.
  *Note (Dec 26):* the switch is built and tested; no reliable way to recognize the program was found (SPEC §2.2.1). The owner dropped the list (Dec 26): the switch is enough.
- [x] **7.12 Overlay widget D "Categories"** (owner request after 3.11; §9.10, after 7.1). A fourth overlay widget next to C: the day's top categories with bars (as the category share in 7.4, from the queries of 7.1.4), items toggleable like the other widgets. One entry in the widget table and one component (R.18); not offered while categories are off. C "Blocks" stays as it is. *Mockup:* `#overlay`.
  *Done when:* view-model tests (top N, private and alias time in their categories without names, empty day) and **manual check:** D shown alone and with C, combined and separate.
- [x] **7.12.1 Fixes from the owner's check of phase 7** (owner, Dec 26). The owner is still testing: **collect here, fix all together only when the owner says so.**
  1. Timeline strips, zoomed in: some bars stay at the same place on the screen however the strip is dragged. Likely cause (not yet proven by a test): bars are keyed by their start time (`timeline/Lane.tsx`), and two background layers can start at the same moment, so React keeps stale bars.
  2. Categories overview: in a narrow card a long category name breaks inside the word, leaving its last letter alone on the next line.
  3. Timeline tooltip near the right edge: it is squeezed to one letter per line and runs off the window (`Strips.tsx` `Tip`: `left` and `translateX` in percent leave it no width there).
  4. Timeline: it should be clear which stretch the tooltip is about (show it on the strip), not only the time and the program below.
  5. Timeline: one unbroken stretch in one window is split into several sections; it should read as one, with its whole start and end. Likely cause (not yet proven): the drawn bar merges several stored pieces, but the tooltip and the click show only the longest piece (`pieces.ts` `Bar.piece`).
  6. The timeline strips take the look of the dashboard's strip, not the small one of today (owner, Dec 26). "By state" has the dashboard's colors, "By category" the categories' colors.
  7. Timeline: "By state" goes back to "By category" when the day changes; the choice should be remembered. Cause: the zoom and the coloring live in `TimelineViews.tsx` `Zoomed`, which is keyed by the day.
  8. Timeline: the date picker does not work. There is no calendar anywhere yet, only the arrows and "Today" (`shell/RangePicker.tsx`); the calendar is planned in P.5. Owner (Dec 26): build it with these fixes: a simple calendar to pick one day; week, month and Custom stay in P.5.
  9. The dashboard's strip can be zoomed and dragged as on the Timeline tab (owner, Dec 26).
  10. Categories: drag and drop onto a category does not work in the tree. Likely cause (not yet checked in the app): the window keeps Tauri's own drag and drop on, which stops the page's on Windows.
  11. Categories: a rule for a local address added under a new sub-category moved no time in the overview, and the time there did not grow. To reproduce: the dev database holds no rule for that category, and no local address was visited on that day.
  12. Categories overview: the list under the cards looks broken. Its text and the highlighted row touch the left edge with no padding and no section around them; the rows have different heights (a row without buttons, such as an alias, is lower); the cards of the two rows differ in height too.
  13. Categories is confusing: give the user **one place** to add rules and make clear how it all works (owner, Dec 26). Approved (owner, Dec 26): rules are added in the Rules tab ("Add rule"); "Move…" in Overview and the rule from the timeline open the same dialog, filled in; it reads as a sentence ("everything from this site counts as …"); its numbers say "the chosen day" and "all history" (14); the screen says that a category is a folder and a rule decides what goes in. Still show the owner the look before it is final.
  14. Rule preview: its times are for all history, while the list behind it shows the chosen day, so the same entry shows two different numbers. The user has to be told which is which.
  15. Categories overview: only the total of a top-level category is seen; its sub-categories cannot be looked at. Cause: the list under a card names a sub-category only when two or more groups have time, and one without time is not listed (`categories/OverviewDetail.tsx`, `overview.ts` `groups`).
  16. Categories, Uncategorized: apps and sites are one long mixed list, hard to search (owner, Dec 26). Idea to show: apps and sites apart, a search box, the most time first.
  17. Categories: the list under a card is hard to read (owner, Dec 26): give each sub-category a section of its own with borders, its color and its total. Show the look together with 13; tokens only.
  **Second check (Dec 26), collected; fix when the owner says so, 18 first:**
  18. **The overlay freezes** with widget D on: it neither updates nor hides. Cause (found in the code): `overlay::prepare` holds the lock of `Overlay::stored` while `categories::fill` takes it again, so the emitter thread deadlocks, with a reader held. Restart is needed. **Fixed:** the tick locks the cache once and hands it on (no test: it needs a running Tauri app); the owner checked: it works.
  19. Timeline: it is not clear what the thin lanes below are, and they cannot be hovered.
  20. Timeline: with keyboard steps and panning left, the tooltip and the frame leave the strip.
  21. The day calendar should sit as the design has it: the date itself in the header ("Day starts at …" under it), not a second date beside the title.
  22. Dashboard zoom: the area being selected is not seen.
  23. Dragging onto a category shows the "not allowed" cursor (a click works).
  24. Overview → Uncategorized is still one mixed list (the Uncategorized tab is fine): apps, sites and aliases apart. Same-named apps also give duplicate React keys there.
  25. Reports: all grey, without the design's colors; names break inside words; the game sessions are a wall of text.
  26. The tray widget appears for a split second and closes.
  27. Dashboard, Categories card: "Uncategorized" breaks inside the word in a narrow window (as in 2 and 25: fix names everywhere at once).
  28. YouTube genre: a music video did not count as Music, and the dev database holds no genre for any video. Retest after reloading the dev extension and the tab (the plan did not say to); if still none, find out why. The owner doubts that genres are a good basis: investigate how reliable YouTube's category is before building more on it.
  29. Compact and Intermediate look the same (top 3 against top 5): the owner sees no point. To decide.
  30. Detailed: "Focus sessions" and "Switching between apps" have no padding, the layout is broken.
  31. The state filter changes only the lists, the blocks' numbers stay: confusing. To decide: categories and productivity per block and per state, whether some blocks are hidden for Passive and AFK, one day strip for every level or not.
  32. The "⋯" menu of a block stays open until clicked again, across the levels, several at once. "What the switch says" is unclear: "Default", naming the level.
  33. Timeline, "By category" showed the state colors, whatever the categories' were. Cause: the bars carried the class `.active`/`.passive`/`.afk`, global color classes of the dashboard. **Fixed**, and the seeded category colors moved clear of the state colors (migration 007); the owner checked: the colors agree.
  34. A button that gives the seeded categories their default colors back.
  35. Timeline legend, "By category": not everything on the strip is in it (Uncategorized, AFK, away).
  **Decided by the owner (Dec 26)**, to build with the fixes:
  - 28: still no genre after reloading the extension and the tab. Genres leave 0.7.0 (remove or switch off what ships, keep applied migrations) and are looked into later, P.6.
  - 29: remove Intermediate; Compact and Detailed stay (the per-block menu too).
  - 31: the state filter changes the blocks' numbers as well as the lists. Categories and productivity stay in the shared cards only, not per block. One day strip for every level.
  - A block with nothing under the chosen state stays in place, showing 0 and "Nothing in this range".
  The check of trust-synthetic-input was badly described (real mouse clicks are Active anyway): needs another way to send input.
  *State (Dec 26, evening):* 19–35 built too (28 as switched off, 33 checked by the owner); 23 needed no code: the owner's dev run had started before the setting. The owner checks.
  *State (Dec 26):* all 17 built. The cause of 1, 5 and 6: the timeline's main strip had the class `.main`, the window's content area, and was squeezed to nothing; what was seen was the background strip. 11 could not be reproduced (a site rule does take a local address: tested). Left: the owner's check.
  *Done when:* each item is fixed, with a test where it is logic, the spec says what changed (§9), and the owner has checked it.
- [x] **7.12.2 Dev matches the DS.1 design** (owner, Dec 27). Compared screen by screen: `ds1/v1` (Classic, calm off) against the dev window. One commit per step.
  - [x] Reports against the design (owner, Dec 28), moved here from 7.12.1's check. Badges, names and bars in the three top lists; rows of categories on one line; days as upright columns; weekday names clear of the hour squares; game sessions by game with all of them in a window. **manual check:** Reports → Detailed, a small and a wide window.
  - [x] The date in the header is the same for every week and month (owner, Dec 28): a past one has a name ("Last week", "Week 49", "Last month", "October") and the date with the calendar under it, on the Dashboard and Categories. **manual check:** step back through weeks and months.
  - [x] Header: the date with a calendar icon under the title opens the calendar (no ▾ on the title, no "day starts at"); Timeline is titled "Timeline · Today".
  - [x] Dashboard: the categories donut beside its list with percents and "What is inside"; the day strip with the legend under it and "Open timeline"; the blocks' explanation lines; Detailed with Browser and Apps side by side, Games under them, the productivity bar, focus sessions beside switching (upright bars), the background list with tiles.
  - [x] Timeline: Strips / As a list in the tool row, lane names left of the lanes, the legend's passive and AFK marks, the "Click a bar" panel.
  - [x] Reports: the main number beside upright day bars, the states in columns, categories and productivity with changes in a column, two tiles (focus session, most-used day).
  - [x] Long lists (owner, Dec 28, after checking the design): a category and each sub-category show how many apps, games, sites and aliases they hold, the first five, and the rest in a window with tabs by kind and a search; Rules and Uncategorized get filters and "how many to show"; in Privacy a long list opens in a window with filters. "Undo last change" says what it takes back, and when. **manual check:** Categories and Privacy with long lists.
  - [x] Categories and Privacy, all their parts, against the design (owner, Dec 28: "a lot of raw text"). Tree in two columns with level, time this week and a "⋯" menu; rules as tables with tags and icon buttons; Uncategorized with badges and "Assign selected" at the top; Day by day as columns; Privacy in pairs with incognito as two cards. Left out: time per alias (no data for it). **manual check:** Categories (both tabs, all three parts) and Privacy, unlocked.
  - [x] Categories: "Overview / Edit categories and rules" tabs, cards with a bar, the columns App or site, Why it is here, Time.
  - [x] Privacy, Settings, sidebar: the header line, the lock beside the locked rules, switches instead of check boxes, Look first, the Pause button. Left out: a lock beside "Privacy" in the menu and "Unlock" in the header (the lock section has "Enter PIN").
  - Owner's check (Dec 27), the dashboard:
  - [x] 1 and 9: the categories donut and list show the 6 largest, the rest as "Other" with a link to Categories; the name inside the donut fits.
  - [x] 2: app tiles get colors (also in the design); broken lines between blocks: GPU rasterization turned off for every window (owner confirmed, Dec 27).
  - [x] 3: the "Game sessions" card goes; a game's row in the Games block opens to its sessions.
  - [x] 4: focus sessions as the design: category squares, its title size; the same titles for switching.
  - [x] 4b: a week or month of focus sessions as the design (facts, upright bars, "Longest three").
  - [x] 5: a long list ("+ N more") opens in a window of its own with its own scroll and Close, everywhere; the design too.
  - [x] 6: no large empty room under the blocks in Detailed.
  - [x] 6b: the room under the blocks also in a window that is not wide.
  - [x] 7: the calendar of the design (Monday first, week numbers, days without data dimmed, a week or month picked whole).
  - [x] 8: the week's strips close together without lines, keeping "21 Mon".
  - [x] When you use the PC as the design: "average of N days", the shade key, hours from the day start on top; empty cells stay visible (owner, Dec 27).
  - [x] Detailed: Browser and Apps are no longer squeezed while their lists load (owner's video, Dec 27).
  - Later (owner, Dec 27): screens should open faster, above all a month on the dashboard; measure the queries first.
  - [x] The same numbers everywhere (owner, Dec 27): every big number is used time, the Games block, game rows, reports and the overlay too; played, passive and AFK are said below or beside it.
  - [x] A window closes on a click outside it (owner, Dec 27).
  - [x] Game sessions window: by date or longest first; short ones hidden, adjustable.
  - [x] Background window: in order, listening, watching, by site and app.
  - [x] Settings, every page, as the design (owner, Dec 27): rows with the control at the right; General in three cards; Overlay as Overlay, Widgets, Session with lists to pick from; AFK first in Tracking; Data and About; a line under each module; Passive and Background no longer fall apart in a wide window.
  - Kept from the dev app and written into `docs/DESIGN.md` (which wins over the mockup): Compact and Detailed only; "Blocks show"; the strip's zoom and Shift-drag; named background lanes; framed sub-categories, the explanation line, one "Add rule" dialog, Uncategorized by kind; "Default colors".
  - Not here, they are tasks of their own: the Custom range (P.5), the light theme (P.2), settings search, reset and more settings (P.3). "How to read this page" stays removed (DS.2.5).
  *Done when:* UI tests pass; `pnpm check:all`; **manual check:** every screen beside the mockup.
- [x] **7.12.3 Every background source is recorded** (owner, Dec 27: music plays while a call is on in Discord, and only one of them was recorded).
  - Each source that plays has its own rows; a layer's total counts shared time once.
  - The timeline shows a second row only where sources of a layer overlap; the Now bar, the background card and its window name every source.
  - Only new time: what was not recorded before cannot be restored.
  *Done when:* tests cover two sources at once (recording, totals, rows); `pnpm check:all`; **manual check:** music and a video together.
- [x] **7.12.4 What counts: passive and background are shown and can be chosen** (owner, Dec 27). Mockup first (`docs/design/ds1`, Settings → Passive and Background), code after the owner approves it.
  - A video makes only the app that plays it passive, while it is in front. A video elsewhere no longer does.
  - The microphone counts for the app that holds the call, and for games.
  - A settings page for Background and Passive: the rules in plain words, what went where, a block list and an allow list kept apart, one of them working; the allow list warns what it loses.
  - The Apps list in Settings becomes a table with search and filters.
  - Fix: app names read from a file with text after the name ("Spotify").
  - New time only.
  *Done when:* tests cover both signal rules and both lists; `pnpm check:all`; **manual check:** the page and a call in Discord.
- [x] **7.12.5 A background list can also hide past time** (owner, Dec 27).
  - Background → Block list and Allow list: "Also hide past time". While that list is on, what it keeps out is left out of the background of past days too. Nothing is deleted.
  - "Seen lately" still shows everything recorded.
  - Passive lists stay for new time only, and both tabs say so.
  *Done when:* tests cover both lists with the switch on and off; `pnpm check:all`; **manual check:** hide and show a blocked site on the dashboard.
- [x] **7.12.7 A full clickable design with marks** (owner, Dec 29; before 7.13). From now on UI is designed first and developed after the owner approves it. The design is the app's own screens in a browser with a lot of made-up data in place of the Rust side (`app/design/`, `pnpm design`), so it cannot fall behind the app; the owner drags a rectangle on the page and writes what to change, and the notes are saved to a local file. Not part of any build.
  *Done when:* every screen, window and long list opens with data; a marked area with its note is saved; the owner has approved the look and the changes are in the app.
- [x] **7.12.8 Small fixes from the owner's full recheck** (owner, Dec 29). "Test a rule" goes from Categories and Privacy; new rules are listed first; what played in the background has a color of its own, not that of passive; the search field of a list window is not cut; the incognito setting names what is really shown ("Private time"); the focus sessions of a week or month show every day of it, the ones to come as empty.
  *Done when:* `pnpm check:all`; **manual check:** each of the six on dev.
- [x] **7.12.9 Designed first: sorting, rule conflicts, reset** (owner, Dec 29). Shown in the design, built after the owner approves it: lists of what happened and played can be sorted by time of day and by length, both ways; a rule that loses names every rule it loses to, the winner is marked, and the order reads without a growing rank number; "Apps and games" can go back to the defaults; the productivity bar says that time without a category counts as Neutral.
  *Done when:* the owner approved the design, the app does the same, `pnpm check:all`.
- [x] **7.12.10 The dashboard's day strip answers as the Timeline's** (owner, Dec 30). The stretch under the pointer or the arrows has a white frame and the Timeline's tooltip; a click or Enter opens the same panel under the strip.
  *Done when:* both use the same code; `pnpm check:all`; **manual check:** hover, click and arrows on a day's strip.
- [x] **7.12.11 An alias can keep the real names** (owner, Dec 30). A new Alias rule chooses whether the real names are stored under the alias (on by default) besides whether it hides past time too. While the rule stands they are never shown, not even after the PIN. Deleting it brings them back if they were stored, and says that it cannot if they were not. Ignore and Hidden stay as they are; rules made before keep nothing. Designed first; then the spec (§6), the database and the app.
  *Done when:* the owner approved the design; tests cover both choices, deleting, and that nothing kept is shown with the PIN; `pnpm check:all`.
- [x] **7.12.12 A search in every block's window** (owner, Dec 30, a note in the design). "All sites", "All apps", "All games" (Compact and Detailed) and the window of one row's pages or titles get a search by name that stays above the list. What a search finds is not folded into "Other".
  *Done when:* each of these windows narrows as one types; tests cover what a search finds; `pnpm check:all`.
- [x] **7.12.13 Small fixes from the owner's second recheck** (owner, Dec 30). The focus ring of a search in a window is not cut off; each changed app in "Apps and games" has its own "Default"; the list of conflicting rules sets the kind of condition apart from what it names; marking an area in the design does not close what the pointer is on.
  *Done when:* each is seen in the design; `pnpm check:all`.
- [x] **7.12.14 The day strip, its tooltip and its panel look finished** (owner, Dec 30, notes in the design). On the dashboard and the Timeline; a title that only repeats the name is not said twice. Designed first.
  *Done when:* the owner approved the design; `pnpm check:all`.
- [x] **7.12.6 Screens open faster** (owner, Dec 27 and Dec 28: before release 0.7.0, after the recheck of everything since 0.6.0 and 7.9). Above all a month on the dashboard. First measure what is slow (`pnpm db:measure`, and each screen's load on a copy of the data), then agree with the owner what to change.
  *Done when:* the times before and after are in `docs/PERF.md`; **manual check:** the owner finds the screens quick enough.
- [x] **7.12.15 The order of "In the background"** (owner, Dec 30: it stands on a line of its own and the word touches the box). It moves to the row of the title and the totals; every list's "Order" and "Show" keep a gap before their box.
  *Done when:* the owner approves it in the design.
- [x] **7.12.16 A review of phase 7** (owner, Dec 30: look over all that was done since the start of the phase). Found and fixed, each with a test:
  - Privacy: the shared read of the Detailed cards (7.12.6) gave Hidden names for up to 5 s after the dashboard was locked.
  - Privacy: "Also apply to past data" of an app rule removed the app although a block or allow list named it; the next new app took its id, and its place on the list.
  - Switching between apps missed a stay whose window kept changing its title, each part being under 5 s.
  - The panel of a clicked bar stayed open with the old bar after a step to another day.
  - "Find in your history" read all history at every key, and an older answer could replace a newer one.
  - "Find in your history" put an app or site named as typed below any with more time and the text only in a title (owner's check, Dec 31); a name now comes first, the matching pages lead a row's pages, and a row found only by a title says "Found in: …" (owner: a minor fix, no design first).
  *Left for the owner:* lists over all time (Uncategorized, the history search) take about 0.7 s with a year of data.
  *Done when:* `pnpm check:all` passes; **manual check:** section 19 of the release's test list.
- [x] **7.13 Release 0.7.0** (added in R.9, as 6.7). Results in `docs/RELEASE.md`.
  *Done when:* the checklist of `docs/RELEASE.md` is reported point by point.

## Polish (after phase 7)

- [x] **P.1 Polish pass** (review after 3.4). Animations (bar and number transitions, honoring `prefers-reduced-motion`), empty states ("No data yet" per card and range), loading states (skeletons instead of blank cards), and fine-tuning against a few weeks of real data. Uses `docs/DESIGN.md` tokens. *Mockup:* the switch "Empty database".
  *Done when:* every dashboard card has an empty and a loading state (component tests for both); **manual check:** a fresh database, a future range and a slow first load each look intentional; reduced motion turns animations off.
  - **Done** (Dec 31; the design was approved by the owner): plates while loading, words instead of zeros, bars, ring and big number glide. New setting `ui.motion` (On by default, Off, As in Windows), asked for by the owner. SPEC §9.1, `docs/DESIGN.md`.
  - "A future range": the arrows and the calendar stop at today, so only the current week or month holds days to come; they show as the empty part of the range.
  - Fixed on the way: in Ledger empty blocks had large gaps.
  - *Verified:* `cardStates.test.tsx` (every card, loading and empty), `useCardStats.test.tsx`, `useRolling.test.tsx`, `motion.test.ts`; screenshots of the design in both layouts.
- [x] **P.2 Light theme** (owner decision after the 3.4 review). A light set of values for every token in `tokens.css` under `prefers-color-scheme: light` (dark stays the default), so the app follows the Windows app mode; light state colors checked for contrast as in R.17.8; `docs/DESIGN.md` gets the light column. *Mockup:* the theme switch; values in `docs/DESIGN.md` and `v1/theme.css`.
  - **Done** (Dec 31; the design was approved by the owner). Decided by the owner: Settings → General → Theme with Dark (default), Light and As in Windows; the tray window and the popup follow it, the overlay stays dark. Setting `ui.theme`; the light values are one block in `tokens.css`; a category's color is drawn darker on white (`site/color.ts`), the stored one stays. Tests: contrast of the light theme, no color left out, following Windows, the popup.
  - **After it** (Dec 31, owner): the tag "Ignore" was too pale in the dark theme (3.97:1); the red of the main window is lighter now (4.54:1), and the contrast test covers tags in every theme.
  *Done when:* no component styles change (only `tokens.css`); a test or script checks that every token has both a dark and a light value; **manual check:** switching Windows between light and dark app mode switches the open app, and the state colors stay readable in both.

- [x] **P.3 Rich Settings screen** (owner request after the 3.5 check). The choice of design and the calm mode exist since DS.2.4. Almost every display choice is configurable, with good defaults, a search box and "reset to defaults" (per setting and for all). Examples: what each block's big number shows (used / active / open), which blocks are visible and their order, the strip merge threshold and minimum bar length, the strip height, whether the dashboard strip fits to active hours by default (4.8), "Show seconds in live timers" (default on, 3.5.4), AFK thresholds, day start hour, time format. The settings table exists since R.13 and the row component since R.17.3, so a new setting is one entry plus its control; the controls are written by hand, and their limits and defaults come from the table (technical choice, Dec 19; the owner may revisit it). The exact list is agreed with the owner before the work starts. Extends §9.7; the AFK and extension tabs from 5.5 / phase 4 move into it. *Mockup:* `#settings`.
  *Done when:* to be refined with its spec addition before work starts; at least store tests (defaults, validation, reset) and a search test.
  - **List agreed with the owner** (Dec 31): search; reset of one setting and of all; which dashboard blocks show and in which order; the big number (used or active); the day timeline (what it starts with, its height); the time format; what the dashboard opens on. Not added: the strip merge threshold, the minimum bar length and "open" as a big number. The defaults stay as the app works now.
  - **Done** (Dec 31; the design was approved by the owner): a page "Dashboard" in Settings, the search, "Reset" and "Reset all…". Seven new settings and the commands `settings_defaults` and `windows_clock_24h`. Tests: every setting's default, limits and damaged values, the defaults of a new install, the Windows time pattern; search, reset of one and of all, order, hiding, time formats, the opening range. SPEC §9.1, §9.2, §9.7, §5.
  - **Design ready, waits for the owner** (Dec 31): the draft is in `app/design/next/` (git-ignored).
  - After the approval: the new keys in the settings table, the defaults asked from Rust instead of `settings/defaults.ts`, the time format of Windows from Rust, tests, SPEC §9.1, §9.2 and §9.7.
- [ ] **P.4 Distribution to other people (O8, X5)** (owner request after 3.6; §10.1). Owner's decisions (Dec 31): no portable ZIP; the user guide in English and Ukrainian; first given to people the owner knows; VirusTotal allowed for the finished installer; the extension goes to the Chrome Web Store, but only after phase 8 (every update waits for a review there), until then it is loaded from the app's folder; checked on the owner's laptop with Windows 10, not in a virtual machine; a website after the MVP (`docs/IDEAS.md`). Prod stays on 0.7.0.
  *Done when:* **manual check** (`docs/CLEAN-PC.md`): on a clean Windows 10 account without admin rights the installer runs with no setup; uninstall with "delete data" leaves no data dir or HKCU keys; the AV scan result is recorded in `docs/RELEASE.md`. Windows 11 with normal rights stays open until somebody has it.
  - [x] **P.4.1 Uninstalling leaves nothing** (Dec 31). The uninstaller left the native host's keys of five browsers, and a host that a browser still ran locked the data folder. Both fixed in `nsis/hooks.nsh`; `pnpm release:check` tests it with keys, a folder and a running program of its own.
  - [x] **P.4.2 Texts and instructions** (Dec 31). `README.md`, `README.uk.md`, `PRIVACY.md`, `docs/STORE.md` with `pnpm ext:store`, `docs/CLEAN-PC.md`.
  - [x] **P.4.3 A name and an icon** (owner, Dec 31). Activity Tracker, with Tauri's icon, becomes **Hourprint** with the ring of the day (variant A of five). Done with it: the setup replaces the old program (tested by `release:check` with a stand-in; the real upgrade is in `docs/CLEAN-PC.md`). Then the inner names too, while nobody else uses the app (owner): identifier, data folder, program, pipe, native host; the first start moves the data (§10.1), migrations 012 and 013. The repository keeps its name.
  - [x] **P.4.8 The build folder filled the disk** (owner, Dec 31). `target/debug` had grown to over 330 GB. Cargo keeps every old build, and each build of the app also made a static and a dynamic library that only phones need (Tauri's template), 1 GB each time. Now only the library that the program links is made; the old builds are deleted. When it grows again: `cargo clean` (`docs/QUALITY.md`).
  - [x] **P.4.4 Release 0.8.0** with the polish (P.1–P.8); Defender, then VirusTotal; the kit for the laptop in `releases/clean-pc/`. Done Dec 31, but Microsoft on VirusTotal takes the installer for a virus; the owner leaves it so.
  - [x] **P.4.5 The check on the laptop** (`docs/CLEAN-PC.md`; Dec 31). Installing, both upgrades, the move of the data, autostart, a program run as administrator and uninstalling passed (`docs/RELEASE.md`). The laptop has Windows 11, so Windows 10 stays unchecked.
  - [x] **P.4.9 Fixes of what the check found**, released as 0.8.1 (Dec 31).
    - [x] The README did not say that ↻ fails after an update from Activity Tracker, nor that the window opens at the first start; the warning about an old extension still had the old name.
    - [x] "Active 0 s 15%" on the dashboard: with a total over a minute, the parts are rounded to whole minutes, so a part under a minute is 0 (`splitUnits`). A part under a minute now shows its seconds, as §9.1 says.
    - [x] Categories → Edit categories and rules: in the window's first size a long word of a name breaks in the middle. Narrower gaps and time column (design approved by the owner), and the highlight of a row no longer starts right at its content.
    - [x] "Start with Windows" is off after uninstalling without deleting the data and installing again: the uninstaller removes the entry, and the app turns it on only when there was no database. Now the uninstaller leaves a mark beside the kept data (§9.11), and the next install turns it on again (owner, Dec 31).
    - **Looked at, no fault:** the extension reconnected because the owner was removing and adding it. The migrations that ran again in the log are the defaults of Settings, read from a database in memory. `<elevated>` for 1 s is a process that Windows did not let the app open. The start 4 min after sign-in was Windows' own queue: the app was the last of its list and ready in 0.03 s.
    - **Not explained:** 21 s with input counted as AFK while programs made much of the input (such input does not count, §2.2.1).
  - [x] **P.4.10 What the owner found in 0.8.1 on prod**, released as 0.8.2 (Jan 1).
    - [x] The app's own row was called "Hourprint DEV": the dev build has the same program name, was in front first and gave the row its name. Now the own program is always "Hourprint"; migration 014 corrects a stored one.
    - [x] The newest seconds of the day strip were a separate piece without the program, only "Active", until the next question to the database (10 s). The live update now says whose each piece is (no titles, addresses or categories), and the strip on the dashboard and the Timeline join it to the stored pieces; the tooltip and the side panel grow with it.
    - [x] The path of the extension's folder began with `\\?\`, which Windows adds.
    - [x] A button that copies this path; the path on a line of its own (design approved by the owner, Jan 1).
    *Done when:* tests for the name, the migration, the live pieces and the path; **manual check (dev):** the newest end of the strip names the program at once; the path is copied with one click.
  *Normal rights (Dec 31):* UAC is off on the owner's PC (`EnableLUA = 0`), so the tracker, the browser and the installer have always run as administrator there; a start with `runas /trustlevel:0x20000` stays elevated too. Nobody has seen the app run as others will. So the check needs an account without admin rights, with a real sign-in, on a Windows with UAC on (a virtual machine is best; the user of Windows Sandbox is an administrator, so it is not enough). To look at there: the setup asks for no rights; tracking, sound and the browser connection work; "Start with Windows" works after a sign-in; and step 1 of 2.10: type for 4 min in a terminal opened as administrator, the time stays active and the program has its name.
  *Antivirus:* Microsoft Defender on this PC first; VirusTotal only if the owner allows it, since the file goes to other companies.

- [x] **P.5 Date picker** (owner, Dec 19). The range picker gets a calendar: a click on the date opens a month view to pick a day, a week or a month at once, besides ◀ ▶ (§9.1); and the range Custom with a first and a last day, also in the statistics commands (owner, Dec 22). Days without data are dimmed; days after today can't be picked. *Mockup:* a click on the date.
  *Done when:* component tests (pick a day, a week, a month; no future day); **manual check:** jump to a day three weeks back in two clicks.
  - A day, a week and a month are picked in the calendar since 7.12; Custom is what was left.
  - **Built** (Dec 31, design approved by the owner): "Custom" beside Day / Week / Month (`RangeArg::Days`), two clicks or Last 7 / 14 / 30 / 90 days. Owner's wish with the approval: the wheel scrolls every calendar, and an arrow first goes to the start of the shown month.
  - Totals per day (Ledger's days, Categories "Day by day") were limited to 31 days; now ten years. The strips keep 31.
- [x] **P.6 YouTube genre, investigate** (owner, Dec 26; 7.12.1 item 28). The genre of 7.10 never reached the database in the owner's check, also after the extension was reloaded. Find why, and whether YouTube's category (chosen by the uploader) is reliable enough to sort by at all; then the owner decides whether it comes back.
  *Done when:* the reason is written down and the owner has decided.
  **Reason (Dec 31):** the scripts work, but often are not in the page. Chrome adds a manifest's content scripts only to pages loaded after the extension; `video.js` is put into open tabs by `inject.js`, the genre scripts never were. Tried with the extension of c175ec2 in a clean Chrome: a YouTube tab open before the extension was loaded gives no genre, also for the next videos opened in it, because YouTube changes videos without loading a page; after F5 or in a new tab every video gave its genre, the next ones too. After the extension is loaded again the same tab is silent until F5. So "never reached the database" was not quite so: the dev database got a genre for 5 videos on Dec 27–28, after the check. Not explained for certain: the owner had also reloaded the tab on Dec 26; perhaps before the last of several quick extension reloads. Second gap: the scripts run on `www.youtube.com` only, not on `music.youtube.com`, whose page gave no player data in the same way; its videos never had a genre.
  **Reliability (Dec 31):** the uploader's category of up to 10 results for each of 13 general searches (small sample): music 37 of 40 "Music", games 27 of 30 "Gaming", comedy 10 of 10, phone reviews 9 of 10 "Science & Technology". Mixed: programming lessons (Science & Technology / Education), documentaries, recipes, vlogs. Good enough for Music and Gaming, not for the rest.
  **Decided (owner, Dec 31):** removed for good: the scripts, the field of the protocol, the rule condition and the stored data (migration 011). For music on `music.youtube.com` a site rule is enough.

- [x] **P.7 CPU with a game in front** (owner, Dec 31; after release 0.7.0). In the long run of 7.9 the app took 0.43 % of one core with a game in front and 0.20 % before it (budget 0.5 %, `docs/PERF.md`). Find out why before changing anything: measure each source with a game running and without (`pnpm perf sources`), the rest of the app apart from them, and rule out what is not the app (the clock speed of the CPU, a voice chat running beside).
  *Done when:* the cause, with numbers, is in `docs/PERF.md`; then either a fix measured before and after in the same game, or the owner agrees to leave it.
  **Cause (Dec 31):** not the game but the mouse and the sound: the events thread woke for every mouse message, and while something sounds, a snapshot of all processes was taken every 10 s. Both fixed; the two threads take 0.20 % instead of 0.42 % in the same game (`docs/PERF.md`).

- [x] **P.8 A long category name in "Add rule"** (owner, Dec 31: left for the polish). With a very long category name the window gets a horizontal scroll bar: the list of categories makes its part wider than the window. The design (`pnpm design`) shows it.
  *Done when:* no window of the design scrolls sideways with its long names.
  *Done Dec 31:* also the "Undo last change" window, and the Rules and Uncategorized tabs in a narrow window. Checked by opening the windows of all six screens at 1100 and 800 px.

## Phase 8: Post-MVP (to be detailed before starting)

Checked against the new architecture in R.9. Each item says where it plugs in. A *module* gets a row in the module table and a switch. A *stage* adds names before the privacy gate, so rules apply to them too.

- [ ] 8.1 Goals and limits with local notifications (per category/app/site, daily/weekly). *Module; uses Categories.*
- [ ] 8.2 Focus mode (Pomodoro) using the focus-session logic of 7.5. *Module.*
- [ ] 8.3 History search (normal-level titles/URLs only; aliases searchable by name or by re-hashing a typed address). *Module that only reads; Hidden time only with the PIN (6.0).*
- [ ] 8.4 Project tracking from editor window titles (VS Code, JetBrains patterns). *Module with a stage.*
- [ ] 8.5 Steam (game names/ids) and Spotify (track metadata) integrations, local only. *Two modules, each with a stage; no network.*
- [ ] 8.6 CSV/JSON export (🔒, aliases applied). *Reads through the one definition of counted time.*
- [ ] 8.7 SQLCipher database encryption (opt-in, key handling via DPAPI or PIN). *`tracker-store`; devtools and backups need the key too.*
- [ ] 8.8 DirectInput gamepads via gilrs (*a second way to read pads inside the gamepad module*); data retention/compaction settings (*`tracker-store` and the settings table*).
- [ ] 8.9 Background analytics (review after 3.4): combinations of `main` and background layers ("during CS2 you mostly watch YouTube"), background time by site and title, and a separate **Background** block with Compact and Detailed modes. *Part of the background module: queries and cards.* *Done when* (to be refined with its spec addition): query tests for overlap of a `main` app with `bg_watch`/`bg_audio` sites on fixtures, and the block shows them.
- [ ] 8.10 Xbox Game Bar widget (owner request after 3.7): the overlay (§9.10) as a Game Bar widget, so it also works over exclusive-fullscreen games. Needs a packaged (MSIX) UWP widget talking to the app locally; to be detailed before starting. *A service; its contents come from the widget table (R.18).*
- [ ] 8.11 Firefox support (owner decision in 4.0): host manifest location and registry key for Firefox, `allowed_extensions` (extension id) instead of `allowed_origins`, MV2/MV3 differences (background script vs service worker, `browser.*` APIs), and the host's origin mapping for a Firefox caller. The protocol and native host are browser-neutral since phase 4, so no rework there. *Part of the browser module; the browser itself is one entry in the list of R.11.1. Its titles follow the decision in 6.0.*
- [ ] 8.12 Real favicons (owner idea after 4.6.2): the extension sends the tab's `favIconUrl` (data or cached image the browser already has; the app never fetches anything), stored locally per site (small PNG, size-capped), shown instead of the letter badges; the colored letter stays the fallback. Privacy: icons follow the site's privacy level (none for ignored / alias / private), so they pass the gate with the site. To be detailed before starting. *Part of the browser module.*

After phase 8, with the final extension (owner, Dec 31; were P.4.7 and P.4.6):

- [ ] **P.4.7 The store's extension ID in the app.** Step 1 of `docs/STORE.md` (owner) gives the ID, then step 2 there.
- [ ] **P.4.6 The extension is published** (step 3 of `docs/STORE.md`, owner; needs a push for the privacy policy).

Each post-MVP item gets a short spec addition and its own "done when" before work starts.
