
# Tasks

Work **one task at a time**, in order. After each task, run the build, tests and lint (see `CLAUDE.md`) and tick the box. Section numbers (§) refer to `docs/SPEC.md`.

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
- [x] **3.12 Modular overlay + Settings sections** (owner request after 3.11; §9.7, §9.10; mockup `docs/design/design-overlay.html`). Settings gets sub-sections in a left list (General · Overlay · Tracking · Data), one page each; the overlay settings move to Overlay. The overlay is made of widgets, any combination on: **A Mini pill** (one line: app, session time, AFK), **B Card** (session time big, today's state bar, today used / AFK, a game line with a game in front), **C Blocks** (Browser / Games / Apps today with bars, as in Compact); item checkboxes per widget. Layout **Combined** (enabled widgets stacked in one panel, order chosen in Settings, moved together) or **Separate** (each widget its own panel; Move mode drags each one; positions saved per widget and monitor). Window architecture: separate Tauri windows (one WebView each) vs one full-screen transparent click-through window holding all panels (one WebView; must not hurt games or input): measured, one picked, reasons in §9.10 and `docs/PERF.md`.
  *Done when:* tests for the widget view models (A, B, C; items off; game in front or not; privacy), the settings (defaults, migration of the 3.11 keys, validation, widget order, per-widget positions clamped / moved to the primary monitor); both architectures measured (RAM, CPU, input/game impact) in PERF.md; **manual check:** Settings sub-sections; each widget alone and combined over a normal app and a borderless game; Combined order and one Move; Separate with each widget dragged and kept after a restart; clicks pass through everywhere except in Move mode.
- [x] **3.13 Release 0.3.1** (owner request after the 3.12 check). Version `0.3.1` in all manifests, `CHANGELOG.md` entry (overlay widgets, Settings sections, the big-number fix from 3.10.1), tag `v0.3.1`, installer per `docs/RELEASE.md`.
  *Done when:* **manual check** on the owner's PC: installing over 0.3.0 keeps the data and leaves a `tracker-0.3.0-…` backup in `backups\`; Settings shows the sections and Data says 0.3.1; the overlay (off by default) can be turned on in prod and works as in dev; autostart still starts it in the tray.

## Phase 4: Browser extension (active tab) via Native Messaging

- [ ] **4.0 Ask: Firefox support?** (review after 3.4). The plan registers only Chromium browsers. Before starting phase 4, ask the owner whether Firefox is needed; if yes, update §7 (manifest location, `allowed_extensions` instead of `allowed_origins`, MV2/MV3 differences) and the phase 4 tasks first.
  *Done when:* the owner's answer is recorded here and §7 matches it.

- [ ] **4.1 Protocol types.** `browser/protocol.rs`: serde types for all §7.3 messages and a length-prefixed framing codec (read/write, 1 MB cap).
  *Done when:* round-trip tests for every message and the framing tests (partial reads, oversize rejection) pass.
- [ ] **4.2 native-host crate.** Add `native-host` to the workspace: stdio ⇄ pipe relay, retry every 5 s, exit on stdin EOF. One binary for both flavours: it maps the caller origin (first argument) to the prod or dev pipe and exits on an unknown origin (§7.1).
  *Done when:* an integration test with an in-process pipe server relays frames both ways; the release binary is < 1 MB.
- [ ] **4.3 Pipe server + registration.** Named pipe with a current-user-only DACL; the app writes the host manifest and HKCU registry keys for all Chromium browsers on startup (idempotent). Pipe name, host name and manifest location per flavour (§7.1).
  *Done when:* after app start, `reg query` shows the keys and the manifest path exists; a test client can connect and receives `hello_ack`.
- [ ] **4.4 Extension MV3.** `manifest.json` (fixed `key`, `tabs` + `nativeMessaging`, `incognito: not_allowed`), service worker: connect, `hello`, `tab`/`focus_none`/`keepalive`/`resync` handling, reconnect with backoff. Prod and dev keys (two IDs); `pnpm ext:dev` writes the gitignored `browser-extension-dev/` copy with the dev key, "DEV" name and dev host name in `flavour.js` (§7.1).
  *Done when:* **manual check:** load it unpacked in Chrome; the host process appears; switching tabs produces `tab` messages (seen in a debug log of message types only).
- [ ] **4.5 URL normalization + tab attribution.** §5.1 normalization (with tests), §7.4 matching of tab to window, `url_id`/`site_id` on browser segments, "no extension data" fallback.
  *Done when:* unit tests for normalization (query allowlist, www, fragments) and attribution (title match, stale data) pass; **manual check:** switching between YouTube and GitHub tabs produces separate segments with domains.
- [ ] **4.5.1 Per-item URL parameters** (review after 3.4). Check that §5.1 normalization keeps the parameters that identify one item, so each item is its own entry in Detailed mode: YouTube `v` (also on `m.youtube.com`, `youtu.be/<id>` and `/shorts/<id>`), and similar keys on other sites the owner uses (collect them from a day of real URLs, counts only). Extend the §5.1 allowlist where needed.
  *Done when:* normalization tests show two YouTube videos give two URLs and tracking parameters (`t`, `si`, `utm_*`, `feature`) are dropped; §5.1 lists the final allowlist.
- [ ] **4.6 Top sites.** `stats_top(block=browser)` grouped by eTLD+1 (embedded PSL subset); the Browser block shows sites.
  *Done when:* query tests pass, and the dashboard shows the top sites today.
- [ ] **4.7 Popup.** Status (tracking/paused/app not running) and current site. The "Hide this site" button is present but disabled until phase 6.
  *Done when:* **manual check:** the popup reflects pause state within 2 s.
- [ ] **4.8 Dashboard strip: fit to active hours** (owner request after 3.5.2; dashboard, not browser). An option on the day timeline card to fit the strip to the active hours (first to last tracked minute of the day, with a small padding, e.g. 15 min rounded out to the hour) instead of the full day; hour labels follow the shown span; the week view fits all seven strips to one shared span. Its default comes from Settings (P.3).
  *Done when:* tests for the fitted span (padding, rounding, empty day → full day, week → shared span) and for ticks on a fitted span; **manual check:** a day used 09:00–23:00 fills the strip with those hours.

## Phase 5: Passive state, gamepad, per-app thresholds, background layers

- [ ] **5.1 Audio source.** Render-session enumeration (2 s cache), peak meters, process-family attribution (§2.4), 5 s hysteresis.
  *Done when:* unit tests for family matching and hysteresis pass; **manual check:** a YouTube video playing in Chrome is reported audible for `chrome.exe`.
- [ ] **5.2 Fullscreen + mic sources.** Rect-vs-monitor check, shell exclusions; capture-session activity.
  *Done when:* an `#[ignore]` smoke test reports fullscreen for F11 Chrome and mic for a voice recorder app.
- [ ] **5.3 Gamepad source.** XInput polling with deadzones and a slow re-probe of empty slots.
  *Done when:* unit tests for deadzone/packet logic pass; **manual check:** moving a stick in a background window keeps the state `active`.
- [ ] **5.4 Passive state + policies.** Signal flags in pending runs, `passive_reason` bits, policy `all/mic_only/none`, extension tab `audible` overrides process audio.
  *Done when:* §4.4 cases 5, 6 and 7 pass.
- [ ] **5.5 Per-app thresholds and kinds.** Resolution order (§4.2), `apps.kind`/threshold/policy editing in Settings (AFK tab). Kind detection and `app_set_kind` exist since 3.4.1; this task adds their UI, including "back to automatic".
  *Done when:* case 13 passes; **manual check:** set a game to 30 s and confirm AFK after 30 s idle in it.
- [ ] **5.6 Background layers.** `bg_watch` (other monitor + audible, or audible non-focused browser tab) and `bg_audio`.
  *Done when:* case 14 passes; **manual check:** a video on monitor 2 while typing on monitor 1 yields `bg_watch` segments and the main segments stay `active` in the editor.
- [ ] **5.7 UI for passive/background.** Passive shown in the summary bar and day strip; the Games block shows "open · played"; a background total card.
  *Done when:* **manual check:** watching a 5-min video without input shows ~5 min passive, not AFK.

## Phase 6: Privacy: ignore, aliases with hashes, PIN

- [ ] **6.1 DPAPI + salt.** `privacy/dpapi.rs` (protect/unprotect), `salt.bin` creation, `hash.rs` (`sha256(salt ‖ addr)` hex).
  *Done when:* tests: round-trip DPAPI, a stable hash for the same salt/input, different hashes for different salts.
- [ ] **6.2 Rule engine.** `privacy/rules.rs`: matching (`url`/`domain` with wildcard/`title`/`app`), precedence, ignore-beats-alias; a pure function `apply(sample) → FilteredSample` implementing the §6.3 table.
  *Done when:* a table-driven test covers every row of §6.3 and every precedence case.
- [ ] **6.3 Collector integration.** The filter runs before merging/storage and on the live tray sample; blacklist; incognito/`focus_none` handling; extension-disconnected title suppression (§6.6); logging scrubbed.
  *Done when:* tests assert that no title, URL or app of an ignored/aliased target reaches the writer; a grep test of the log output in a scripted run finds no test titles.
- [ ] **6.4 PIN.** Argon2id set/verify, unlock session (5 min / window close), throttling with persisted lockout, 🔒 checks on commands.
  *Done when:* tests cover the lockout doubling and that locked commands return `PinRequired`.
- [ ] **6.5 Privacy screen.** Rules/aliases/blacklist/PIN UI per §9.6, the neutral-alias hint, threat-model text, "remove past data" (🔒).
  *Done when:* **manual check:** alias `reddit.com` → "Reading" (category Learning); browse Reddit; the dashboard shows "Reading" only; `sqlite3` shows no reddit title/URL rows created after the rule.
- [ ] **6.6 Quick add + private mode.** Extension "Hide this site" (Ignore/Alias…, alias list via `get_aliases`), tray "Hide current app", private mode toggle (🔒 to turn off early).
  *Done when:* **manual check:** hide a site from the popup, and the next visit to it records nothing; private mode records only "Private time".

## Phase 7: Categories, timeline, detailed and intermediate modes, weekly report

- [ ] **7.1 Categories core.** Category tree + rules resolution (§5.3), seed data, write-time categorization, background re-apply job in batches.
  *Done when:* precedence tests pass; changing a rule recategorizes 100k fixture segments in < 5 s without blocking the collector.
- [ ] **7.2 Categories screen.** Tree editor, rules list, rule test box, re-apply progress.
  *Done when:* **manual check:** adding `title: Jira → Work` moves today's Jira time to Work.
- [ ] **7.3 Timeline screen + manual fix.** Per-layer strips colored by category, zoom, tooltip, select/drag-select → set category (`category_manual`), "create a rule", "hide this". Zoom and navigation (owner request after 3.5.2): drag-select a range to zoom into it, zoom presets (whole day / active hours / 6 h / 1 h), mouse-wheel zoom around the cursor and pan (drag or Shift+wheel); the display smoothing (3.5.2) scales with the zoom, so bars get wider and finer as you zoom in, down to the exact segments. Drag-to-zoom and drag-to-select need separate gestures (e.g. drag zooms, Shift+drag or a select mode selects): decide and write it into §9.3 before building.
  *Done when:* **manual check:** recategorizing a range updates the dashboard totals; manual categories survive a rule re-apply (test).
- [ ] **7.4 Intermediate mode.** Top 5 per block; category share donut.
  *Done when:* switching the level shows the top 5 lists matching the `stats_top` tests.
- [ ] **7.5 Detailed mode + stats.** Block drill-downs (sites → pages, games → sessions, apps → titles), heatmap, focus sessions, context switches (§8) with SQL/logic tests; PIN gate when enabled.
  *Done when:* tests for focus sessions, context switches, game sessions and the heatmap pass on fixtures; **manual check:** the Detailed view shows today's game session with played vs AFK.
- [ ] **7.6 Per-block levels + click-to-expand.** `ui.block_levels`, the "Always show as …" menu, Compact click expands only that block.
  *Done when:* **manual check:** set Games = Detailed, Browser = Compact; this persists across restarts.
- [ ] **7.7 Weekly report.** Short and detailed versions (§9.4), trends vs the previous week, local "report ready" notification.
  *Done when:* report tests on a two-week fixture produce the expected deltas; **manual check:** the report renders for last week.
- [ ] **7.8 Tray widget.** Frameless Compact view near the tray, destroyed on close/blur.
  *Done when:* **manual check:** the widget opens from the tray and closing it leaves no WebView process.
- [ ] **7.9 MVP hardening.** 1 h soak with a game running: RAM, CPU, DB growth recorded in `docs/PERF.md`; source-thread panic restart (§10).
  *Done when:* the budgets in SPEC §0 are met and the numbers are written down.
- [ ] **7.10 YouTube genre → categories.** §7.6: first verify on the live site where the video category can be read (player data `microformat.playerMicroformatRenderer.category`) and that it updates on in-page navigation; then a MAIN-world + isolated content script on YouTube, `genre` in `tab`/`audible` messages (accepted only for the matching video id), migration with `genres`, `urls.genre_id` and the `genre` rule type, precedence `url_prefix` > `genre` > `domain`, seed rule `Music` → Music, the rule test box shows the stored genre. Privacy: genre stored only with a stored URL.
  *Done when:* protocol round-trip tests with and without `genre`; category precedence tests (`genre` beats `domain`, loses to `url_prefix`, no genre → domain rule); a test that an aliased/ignored YouTube URL stores no genre; a late genre does not split the segment; **manual check:** play a music video and a non-music video on YouTube (also one in a background tab), and the dashboard shows the first under Music and the second under Video.
- [ ] **7.11 Trust synthetic input** (review after 3.4). §2.2.1 known limits: a Settings toggle "trust synthetic input" and a per-app exception list (e.g. remote desktop tools, the on-screen keyboard) whose synthetic input counts as activity. Default off; the 2.9 diagnostics keep running.

- [ ] **7.12 Overlay widget D "Categories"** (owner request after 3.11; §9.10, after 7.1). A fourth overlay widget next to C: the day's top categories with bars (as the category share in 7.4), items toggleable like the other widgets. C "Blocks" stays as it is.
  *Done when:* view-model tests (top N, private and alias time in their categories without names, empty day) and **manual check:** D shown alone and with C, combined and separate.
  *Done when:* tests that synthetic input keeps an excepted app active, does not for other apps, and does everywhere with the global toggle on; **manual check:** with `osk.exe` excepted, typing on the on-screen keyboard for 4 min keeps the state active.

YouTube genre (review after 3.4) is already planned as task 7.10.

## Polish (after phase 7)

- [ ] **P.1 Polish pass** (review after 3.4). Animations (bar and number transitions, honoring `prefers-reduced-motion`), empty states ("No data yet" per card and range), loading states (skeletons instead of blank cards), and fine-tuning against a few weeks of real data. Uses `docs/DESIGN.md` tokens.
  *Done when:* every dashboard card has an empty and a loading state (component tests for both); **manual check:** a fresh database, a future range and a slow first load each look intentional; reduced motion turns animations off.
- [ ] **P.2 Light theme** (owner decision after the 3.4 review). A light set of values for every token in `tokens.css` under `prefers-color-scheme: light` (dark stays the default), so the app follows the Windows app mode; light state colors checked for contrast; `docs/DESIGN.md` gets the light column.
  *Done when:* no component styles change (only `tokens.css`); a test or script checks that every token has both a dark and a light value; **manual check:** switching Windows between light and dark app mode switches the open app, and the state colors stay readable in both.

- [ ] **P.3 Rich Settings screen** (owner request after the 3.5 check). Almost every display choice is configurable, with good defaults, a search box and "reset to defaults" (per setting and for all). Examples: what each block's big number shows (used / active / open), which blocks are visible and their order, the strip merge threshold and minimum bar length, the strip height, whether the dashboard strip fits to active hours by default (4.8), "Show seconds in live timers" (default on, 3.5.4), AFK thresholds, day start hour, time format. All settings live in one settings store (typed keys with defaults and validation in Rust, one `settings_get`/`settings_set` path), so a new setting is one entry plus its control. Extends §9.7; the AFK and extension tabs from 5.5 / phase 4 move into it.
  *Done when:* to be refined with its spec addition before work starts; at least store tests (defaults, validation, reset) and a search test.
- [ ] **P.4 Distribution to other people** (owner request after 3.6; §10.1). NSIS installer (WebView2 bootstrapper embedded) and a portable ZIP; first run needs no setup; no admin rights anywhere (HKCU only); Windows 10 1903+ / 11. Uninstaller offers to delete user data. Manual updates with the 3.9 DB backup. User README (what is collected, nothing leaves the PC, Raw Input reads event headers only, SmartScreen "More info → Run anyway" while unsigned). Antivirus false-positive check before the first share. Chrome Web Store publishing planned; the app works without the extension.
  *Done when:* **manual check:** on a clean Windows 10 and 11 user account without admin rights, the installer and the ZIP both run with no setup; uninstall with "delete data" leaves no data dir or HKCU keys; the AV scan result is recorded in `docs/RELEASE.md`.

## Phase 8: Post-MVP (to be detailed before starting)

- [ ] 8.1 Goals and limits with local notifications (per category/app/site, daily/weekly).
- [ ] 8.2 Focus mode (Pomodoro) using the focus-session logic.
- [ ] 8.3 History search (normal-level titles/URLs only; aliases searchable by name or by re-hashing a typed address).
- [ ] 8.4 Project tracking from editor window titles (VS Code, JetBrains patterns).
- [ ] 8.5 Steam (game names/ids) and Spotify (track metadata) integrations, local only.
- [ ] 8.6 CSV/JSON export (🔒, aliases applied).
- [ ] 8.7 SQLCipher database encryption (opt-in, key handling via DPAPI or PIN).
- [ ] 8.8 DirectInput gamepads via gilrs; data retention/compaction settings.
- [ ] 8.9 Background analytics (review after 3.4): combinations of `main` and background layers ("during CS2 you mostly watch YouTube"), background time by site and title, and a separate **Background** block with Compact and Detailed modes. *Done when* (to be refined with its spec addition): query tests for overlap of a `main` app with `bg_watch`/`bg_audio` sites on fixtures, and the block shows them.
- [ ] 8.10 Xbox Game Bar widget (owner request after 3.7): the overlay (§9.10) as a Game Bar widget, so it also works over exclusive-fullscreen games. Needs a packaged (MSIX) UWP widget talking to the app locally; to be detailed before starting.

Each post-MVP item gets a short spec addition in `docs/SPEC.md` and its own "done when" before work starts.
