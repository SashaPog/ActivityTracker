# PC Activity Tracker: Technical Specification

Status: draft v1 (2026-12-08). Source: `IDEA.md`. Task breakdown: `docs/TASKS.md`.

## 0. Decisions and scope

| Topic | Decision |
| --- | --- |
| Platform | Windows 10 1903+ / Windows 11 only. Platform code lives behind `cfg(windows)` modules; core logic is platform-neutral so it can be unit-tested anywhere. |
| Process model | **One process.** The Tauri app runs the trackers in background threads and lives in the tray. Closing the dashboard window **destroys** the WebView (it is recreated on open), so idle memory stays low. |
| Single instance | `tauri-plugin-single-instance`, one instance **per flavour**: a second launch focuses the existing dashboard; prod and dev may run at the same time. The plugin names its lock after the Tauri identifier, so separate identifiers are enough. |
| Flavours | **prod** (identifier `com.activitytracker.app`: the installed app used daily, task 3.9) and **dev** (`com.activitytracker.app.dev`: `pnpm tauri dev` with the `tauri.dev.conf.json` overlay). The flavour follows the identifier at run time. Each has its own data dir, DB, logs, single-instance lock, native host name, named pipe and extension ID (§7.1, §10.1). Dev shows "DEV" in the window title and tray tooltip and uses a different tray icon. A debug build with the prod identifier refuses to start, so development never writes to prod data. |
| Distribution | Phase 3 ends with a local prod build (set up in 3.9, released as 0.3.0 in 3.10), updated at the end of each phase. Sharing with other people is task P.4 (§10.1): NSIS installer and portable ZIP, per-user install with no admin rights, unsigned at first. |
| Browsers | Chromium family only: Chrome, Edge, Brave, Vivaldi, Opera, Chromium. One MV3 extension. **No Firefox for now** (owner decision, task 4.0); Firefox support is task 8.11. The protocol (§7.3) and the native host are browser-neutral, so adding it needs no rework. |
| DB encryption | Post-MVP (SQLCipher). The MVP uses plain SQLite; the schema needs no changes to add it later. |
| Charts | ECharts (tree-shaken via `echarts/core`). It covers heatmaps, the custom timeline and treemaps with one library. |
| Network | None. No telemetry, no update checks, no remote fonts. CSP blocks all remote origins. Updates are a manual download. (The installer's embedded WebView2 bootstrapper may download WebView2 at install time if it is missing; the app itself never connects.) |
| Resource budget | < 50 MB RAM (app process, dashboard and overlay closed; owner decision after 3.11: the overlay is opt-in and its cost while shown is documented in `docs/PERF.md`, §9.10); < 0.5 % average CPU of one core; DB writes batched to at most one transaction every 10 s in steady state. |

Out of MVP (phase 8): goals and limits, Pomodoro focus mode, history search, editor project tracking, Steam and Spotify integrations, CSV/JSON export, SQLCipher, Linux/macOS.

## 1. Architecture

```
 sampler thread (1 Hz) ───────┐  Heartbeat
 system-events thread ────────┤  SystemEvent (lock/unlock/suspend/resume/shutdown)
 pipe-server thread ──────────┤  BrowserEvent (from native-host relay)
                              ▼
                     collector thread  (owns all tracking state)
                        ├─ privacy filter   (rules applied BEFORE anything is stored)
                        ├─ state machine    (active/passive/afk/away, retroactive)
                        ├─ segment merger   (heartbeats → segments, layers)
                        ├─ categorizer
                        └─ writer           (batched SQLite transactions)
                              ▼
                     SQLite (WAL)  ◄── read-only connection(s) ── Tauri commands ── React UI / tray
```

- Threads talk over `std::sync::mpsc` channels; the collector is the only writer to `segments`. UI commands that write (category fixes, rules, settings) go through a separate write connection; SQLite WAL serializes them. Only the collector writes segments in steady state; manual edits touch disjoint columns (`category_id`, `category_manual`).
- The collector owns a `Clock` trait (`now_ms()` wall clock, `mono_ms()` monotonic ms), so tests drive it with a fake clock (`FakeClock`: `advance` moves both clocks, `jump_wall` moves only the wall clock).
- All Win32 access is isolated in `tracker-core/src/platform/windows/*`. The collector only sees plain structs.

### 1.1 Repository layout

```
Cargo.toml                 workspace: tracker-core, native-host, app/src-tauri, devtools
tracker-core/              Rust library: model, collector, state machine, privacy, categories, db, stats, platform
  src/model/               Heartbeat, Segment, State, Layer, ids
  src/logging.rs           size-rotated log file (§10)
  src/collector/           merger.rs, state.rs (AFK machine), pending.rs, away.rs, live.rs (live snapshot), browser.rs (tab attribution), mod.rs
  src/privacy/             rules.rs, hash.rs, pin.rs, dpapi.rs
  src/categories/          rules.rs, seed.rs
  src/db/                  schema.rs, migrations/, repo.rs (writes), settings.rs, backup.rs (§10.1)
  src/flavour.rs           prod/dev names (§0, §7.1)
  src/pause.rs             pause switch (§6.6)
  src/stats/               range.rs, summary.rs, blocks.rs, top.rs, strip.rs, live.rs; later timeline, heatmap, focus sessions
  src/overlay/             settings.rs, view.rs (widget view models), place.rs (positions) (§9.10)
  src/browser/             protocol.rs (message types, framing), hub.rs (connections), pipe_server.rs, registration.rs, url.rs (§5.1), psl.rs
  src/platform/windows/    pipe.rs, registry.rs, window.rs, idle.rs, gamepad.rs, audio.rs (render sessions and mic), fullscreen.rs, events.rs, process.rs, dialog.rs, instance.rs
  src/runtime.rs           spawns threads, wires channels, shutdown
native-host/               tiny Rust bin: Chrome stdio <-> named pipe relay (no Tauri, no SQLite)
devtools/                  development helpers, not shipped: copy-prod-db (§10.1), code-shape (docs/QUALITY.md)
quality/                   the list of old code-rule violations (docs/QUALITY.md)
app/                       Tauri 2 + React + TS (pnpm)
  src-tauri/src/           commands.rs, tray.rs, tracking.rs, live.rs, overlay.rs, browser.rs, autostart.rs, lib.rs
  src-tauri/tauri.dev.conf.json   dev flavour overlay (§10.1)
  scripts/tauri.mjs        `pnpm tauri` wrapper: adds the dev overlay to `tauri dev`
  src/                     React UI: shell/, dashboard/, settings/, overlay/, charts/, styles/ (tokens.css), api/ (typed invoke wrappers)
browser-extension/         MV3 extension, plain JS (ES modules, `// @ts-check`), no build step
docs/                      SPEC.md, TASKS.md, DESIGN.md, RELEASE.md, PERF.md, design/ (mockups)
CHANGELOG.md               one entry per release
```

`native-host` is a separate crate added to the layout from `IDEA.md`. Chrome starts a fresh host process for each connection, and that process must stay tiny and must not touch the DB. It uses only `tracker-core`'s framing (`browser/protocol.rs`), flavour names and pipe client (`platform/windows/pipe.rs`); the release binary is about 170 KB (task 4.2).

### 1.2 Modules (planned, step 5 of the refactor: R.15)

- **The core is always on:** window in front, input, active / AFK / away, pause, database and backups, settings, statistics, tray, dashboard, and the privacy gate before storage.
- **Modules can be switched off while the app runs:** Browser, Video, Sound, Microphone, Fullscreen, Gamepad, Background layers, Overlay, Privacy; from phase 7 also Categories and Reports. Table and design: `docs/TARGET-ARCHITECTURE.md` §3.
- **Off means:** nothing of the module runs and it records nothing new. Its old data is kept and shown. (Categories and reports are hidden instead.)
- **Needs:** Video needs Browser, Background needs Sound. Without what it needs a module is off; the owner's own choice is kept and works again later.
- **Sound and Microphone** are separate. Sound off: no app sound and no tab sound counts as passive. Microphone off: a call doesn't.
- A switch works from that moment on and never rewrites earlier time.
- **Switching a module off never makes the app less private** (§6.7).

## 2. Data collection

### 2.1 Heartbeat

The sampler thread wakes every 1000 ms (drift-corrected) and emits:

```rust
struct Heartbeat {
    ts_ms: i64,                 // wall clock, UTC epoch ms
    mono_ms: u64,               // monotonic, for gap detection
    window: Option<WindowInfo>, // None: no foreground window, desktop, or minimized
    last_input_ms: i64,         // wall-clock time of last physical kb/mouse input (see 2.2.1)
    last_gamepad_ms: Option<i64>,
    last_synthetic_ms: Option<i64>, // diagnostic only: last synthetic kb/mouse input (see 2.2.1)
    audio_focused: bool,        // focused process family plays audible audio (see 2.4)
    fullscreen: bool,
    mic_active: bool,
    audible_others: Arc<[AudioSource]>, // audible apps (background layers, 3.3)
}
struct WindowInfo { hwnd: isize, pid: u32, exe_name: String /*lowercase*/, exe_path: String,
                    title: String, monitor: isize, rect: Rect }
struct AudioSource { exe_name: String /*lowercase*/, exe_path: String, description: Option<Arc<str>>,
                     focused: bool /*the family in front*/, windows: Vec<SideWindow> /*visible ones*/ }
struct SideWindow { hwnd: isize, monitor: isize, area: i64, title: String }
```

### 2.2 Sources (Win32 via `windows` crate)

| Signal | API | Notes |
| --- | --- | --- |
| Foreground window | `GetForegroundWindow`, `GetWindowTextW`, `GetWindowThreadProcessId` | `IsIconic` or shell classes (`Progman`, `WorkerW`, `Shell_TrayWnd`, `Shell_SecondaryTrayWnd`) → `window = None`. UWP: resolve `ApplicationFrameHost.exe` to the hosted child process via `EnumChildWindows` (the first child owned by another pid; if none yet, report the frame host). |
| Process info | `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION)` + `QueryFullProcessImageNameW`; display name from the exe's `FileDescription` (version resource, read once per process on a cache miss, trimmed, ≤ 80 chars). It fills `apps.display_name` only while that is NULL, so a name set by hand is kept; an app without one shows its exe name. | Cached by `(pid, process creation time)` so a reused pid is not misidentified. If access is denied (elevated process), use `exe_name` = `"<elevated>"` with an empty path, still tracked and not cached. The cache is LRU-bounded (64 processes). The `FileDescription` is read with the path on a cache miss (once per process), not per tick. |
| Keyboard/mouse input | Raw Input (`RegisterRawInputDevices`, `WM_INPUT`); fallback `GetLastInputInfo` | Only input from a physical device counts. See 2.2.1. |
| Gamepad | XInput (`XInputGetState`, packet number change = input; sticks with a deadzone, triggers > 30; a held button or drift inside the deadzone is not new input, letting go is) | Poll connected slots every tick; re-probe disconnected slots every 5 s, at most one per tick (probing an empty slot is slow). XInput works for background processes; Windows.Gaming.Input (gilrs default backend) may not. DirectInput-only pads: post-MVP via gilrs. |
| Audio | Core Audio: `IMMDeviceEnumerator` → default render endpoint → `IAudioSessionManager2` → sessions → `IAudioSessionControl2::GetProcessId` + `IAudioMeterInformation::GetPeakValue` | See 2.4. Re-enumerate sessions every 2 s; read peak meters every tick. |
| Microphone | Same, on the default **capture** endpoints (console and communications role): any session in `AudioSessionStateActive`, checked every 2 s | Global signal (a call in Discord counts while another app is focused). |
| Fullscreen | `MonitorFromWindow` + `GetMonitorInfoW`; window rect (`DwmGetWindowAttribute(DWMWA_EXTENDED_FRAME_BOUNDS)`) equals the monitor rect, ±2 px | Shell classes excluded. A maximized window with a caption or sizing border is not fullscreen: on a monitor without a taskbar it covers everything too. Not used for a browser tab the extension reports (§4.2.1). |
| Video | the extension's `video` message (§7.3): a content script sees the page's `<video>` elements | Browsers with the extension only. See 4.2.1. |
| Lock/unlock | `WTSRegisterSessionNotification` on a hidden top-level window (never shown): `WTS_SESSION_LOCK/UNLOCK`, `WTS_CONSOLE_DISCONNECT/CONNECT`, `WTS_REMOTE_DISCONNECT/CONNECT` | Runs on the system-events thread with its own message loop. Not a message-only window: those do not receive the `WM_POWERBROADCAST` and end-session broadcasts. |
| Sleep/resume | `WM_POWERBROADCAST`: `PBT_APMSUSPEND`, `PBT_APMRESUMEAUTOMATIC` (and `PBT_APMRESUMESUSPEND`, a no-op duplicate) | Same hidden window. |
| Shutdown/logoff | `WM_QUERYENDSESSION` (always allowed) / `WM_ENDSESSION` (wParam TRUE) | The window procedure sends `EndSession` and blocks until the collector has flushed the open segment (at most 4 s); Windows then ends the process. |

### 2.2.1 Physical keyboard/mouse input

`GetLastInputInfo` cannot be the idle source: it also counts synthetic input (`SendInput` and similar). Some games inject input to defeat their own AFK kick; Aion 2, for example, injects one mouse event every ~50 s, so an idle player never reached the AFK threshold. Raw Input tells the two apart: synthetic input arrives with a NULL device handle.

- **Source.** The system-events window (the hidden top-level window above) registers Raw Input for generic mouse (usage page 1, usage 2) and keyboard (1, 6) with `RIDEV_INPUTSINK`, so input arrives while other apps are focused. On `WM_INPUT` it reads only the `RAWINPUTHEADER` (`GetRawInputData(RID_HEADER)`); if `hDevice` is not NULL, it stores the current wall-clock time as the last physical input (an atomic shared with the sampler). The message is then passed to `DefWindowProcW`, as Raw Input requires. This applies to every app; there is no per-app exception.
- **Start.** On registration the last physical input is seeded with the `GetLastInputInfo` time, so the first ticks are not idle.
- **Fallback.** If registration fails, or the window cannot be created, the sampler uses `GetLastInputInfo` and a warning is logged once. Raw Input registration is per process and per device type: a later registration by another component (tao registers mouse and keyboard when the event loop starts and on `set_device_event_filter`) silently replaces ours. The app sets tao's device event filter to `Always` (no registration), and the sampler checks `GetRegisteredRawInputDevices` every 10 s; if either device is no longer registered to our window, it falls back to `GetLastInputInfo` and asks the window to register again.
- **Elevated foreground.** Raw Input may not reach a non-elevated tracker while an elevated window is in front (UIPI); that time would wrongly turn AFK. The process cache also reads each process's token elevation (`OpenProcessToken` + `GetTokenInformation(TokenElevation)`), once per process with the exe info; a token that cannot be read, or a process that cannot be opened, counts as elevated. While the foreground process is elevated and the tracker is not, the sampler uses `GetLastInputInfo` as the idle source and logs once per switch `elevated foreground: using GetLastInputInfo` with the exe (and `elevated foreground left: using raw input` on the way back). An elevated tracker (e.g. UAC off) never switches. Accepted limit: synthetic input to an elevated window counts as input meanwhile, and unmatched input is not counted then (Raw Input may miss all of it).
- **Diagnostics** (logs only; they change no data):
  - *Injected:* the Raw Input window counts `WM_INPUT` events with a NULL device handle.
  - *Unmatched:* the sampler still reads `GetLastInputInfo`. When the input time it reports advanced and, 1 s later, the last physical input is still more than 1 s older than it, Windows saw input that no physical Raw Input matched. This includes injected input, and also input that Raw Input never received (it would mean real input is being missed).
  - Every 60 s the sampler logs, per foreground exe with a non-zero count, `synthetic input in the last minute` with `injected` and `unmatched` counts (at most 32 exes per minute; the rest are summed as `<other>`).
  - The heartbeat carries `last_synthetic_ms` (the latest injected or unmatched input). When the collector turns time AFK (the crossing tick) and synthetic input was seen in the 60 s before it, it logs `turned AFK with recent synthetic input` with the exe, the idle time and the age of the synthetic input.
- **Jitter.** The `GetLastInputInfo` wall time is recomputed every tick from two clocks of different resolution, so the same input reads a few ms differently. The sampler keeps the previous wall time while `dwTime` is unchanged, so the state machine does not see new input every tick.
- **Gamepad** stays a separate source (XInput, §2.2 table); Raw Input is not used for it.
- **Known limits** (accepted for now): input through remote desktop tools (TeamViewer, AnyDesk, Parsec) and the on-screen keyboard is usually injected, so it does not count; touch and pen input is not registered. A "trust synthetic input" setting and a per-app exception list are planned (task 7.11).

### 2.3 Gap and clock handling

- `gap = hb.mono_ms - prev.mono_ms - 1000`: the hole between the end of the previous sample and this one, the same measure as the §3.2 merge rule. If `gap > 3000`: close the open segment at its current end.
- If `gap > 60_000` and no system event was received during it: insert an `away` segment with `away_reason = 'unknown'` from the previous sample's end to this heartbeat (missed sleep, hung process). Pending time stays `active`, as when going away. If a system event was received, its boundaries (§4.3) already cover the gap. While already away, the current `away` segment is extended over the gap instead.
- **Monotonic clock and sleep.** The monotonic clock is Rust's `Instant`, which is `QueryPerformanceCounter` on Windows. Microsoft documents that QPC counts "the time when the machine was in a sleep state such as standby, hibernate, or connected standby" (*Acquiring high-resolution time stamps*), so across a sleep the wall and monotonic deltas agree. Rust itself leaves this unspecified, so the check below does not rely on it. On resume the collector logs `resumed from sleep` with the sleep length on each clock (`wall_ms`, `mono_ms`); equal values confirm the behavior on a given machine.
- If the wall-clock delta and the monotonic delta differ by > 5 s (time change or NTP jump), this check replaces the gap rules: close the open segment and start fresh, and drop the pending buffer (its times are on the old clock; it stays stored as `active`). The deltas are measured from the previous heartbeat and, if a system event arrived since, also from that event; the larger difference counts. So a jump right after an event (e.g. an NTP sync just after resume) is caught even if the monotonic clock had not counted the sleep before it. After a backward jump, the time up to the closed segment's end is already stored: heartbeats before it are dropped and no segment starts before it, so `main` segments never overlap. Never write a segment with `end_ms < start_ms`.
- Smaller backward corrections (≤ 5 s) and sampler jitter are absorbed, not treated as jumps: a sample never starts before the open segment's end (the merger and the pending buffer see the same shifted sample, so the retroactive rewrite still lines up), and after any segment is closed outside the merger (gap, jump) nothing starts before its end; a heartbeat before it is dropped. An `away/unknown` gap that lies wholly before that point is already stored and is not inserted. "Never overlap" means no two `main` segments share any time; an empty segment (`start_ms == end_ms`) holds none.
- On startup, gaps before the first heartbeat are not backfilled. The UI shows them as "No data" (hatched on the day strip, §9.2).

### 2.4 Audio attribution

Chromium (and others) play audio from a child "audio service" process, not the window's pid. A session counts for process `P` when its pid equals `P`, **or** its image path equals `P`'s image path, **or** `P` is among its ancestors (walk `th32ParentProcessID` via a Toolhelp snapshot cached for 10 s, max depth 4). `explorer.exe` never counts as an ancestor: it starts most apps, so an Explorer window in front would own the music player started from it. System sounds are ignored.

`audible` = the peak value > 0.001 at any read within the last 5 s (5 s hysteresis bridges quiet moments in speech).

For browsers with a connected extension, the **active tab's `audible` flag** replaces process-level audio for the focused window (a background tab playing music does not make the focused tab "passive"). A browser window without extension data (none connected, unreported, incognito) uses process audio.

## 3. Segments: merging

### 3.1 Segment key

The collector turns each heartbeat into a **sample** after privacy filtering (section 6) and state evaluation (section 4):

```
SampleKey { layer, state, app_id?, title_id?, url_id?, alias_id?, private: bool, away_reason? }
```

A heartbeat at `ts` covers `[ts, ts + 1000)`.

A heartbeat with `window = None` (desktop, minimized window, no foreground window) yields a `main` sample with `app_id` and `title_id` NULL, shown as "Desktop". Desktop time is **not** used time and is in no block or top list; the dashboard shows it apart, next to Away (§8). An empty window title is stored as `title_id` NULL.

### 3.2 Merge rule

```
if open.key == sample.key && sample.ts - open.end_ms <= MERGE_GAP_MS (3000):
    open.end_ms = sample.ts + 1000
else:
    close(open); open = new Segment(start = sample.ts, end = sample.ts + 1000, key)
```

- Any key change (title change, tab change, state change) closes the segment. No minimum duration; the UI hides tiny segments by aggregation, not deletion.
- **Persistence:** segment writes are batched in memory and flushed every 10 s (monotonic time): one transaction containing all closed segments, inserts and the open segment's `end_ms`. A new segment is inserted by the next flush, not when created. A crash loses ≤ 10 s.
- A flush also happens at once on a system event that changes the away state, before a retroactive rewrite (§4.3), on an explicit flush request (end session) and on shutdown. A failed flush keeps the batch and retries it at the next flush.
- Dictionary rows (`apps`, `titles`, …) are written when first seen, since segments need their ids; a known window costs no write.
- Readers therefore see stored data up to 10 s old; the dashboard adds the newer time from the collector's live snapshot (§9.9, live updates).
- Main-layer segments never overlap (invariant, covered by a test helper `assert_no_overlap(layer)`).

### 3.3 Layers

| Layer | Content | Affects main state? |
| --- | --- | --- |
| `main` | focused window, one state each | it *is* the main state |
| `bg_watch` ("Watching") | a video that can be seen beside the window in front: a tab in which the extension reports a visible playing video (any monitor, §4.2.1), or a visible window of another audible non-browser app on a **different monitor** than the foreground window. Never a music app or music site. | no |
| `bg_audio` ("Listening") | sound without a visible video: a tab that is audible in a background tab or a covered or minimized window, or without a video; music apps and music sites whether visible or not; minimized, covered or same-monitor players. | no |

At most one source per layer at a time, so neither total exceeds the clock: what can be heard before a silent video, then the one already recorded, then the first.

Background layers are recorded while the main state is `active`, `passive` or `afk`, **pending time included**; only `away` and a pause stop them. They have `state = 'passive'` and `passive_reason` 1 (sound), 8 (a visible silent video) or 9 (both). Privacy rules apply to them the same way.

Details (tasks 5.6 and 5.6.1; `collector/background.rs`):

- **Source.** While something is audible (§2.4, 5 s hold), the sampler lists the audible apps with their top-level windows every 2 s and on a focus change (~0.3 ms; nothing is listed in silence). A sound belongs to the app whose window's process family it is in, else to its own process. Hidden, cloaked (another virtual desktop), shell and tool windows do not count. With nothing in front (the desktop) every monitor counts as another one.
- **Browsers with the extension:** the tabs of its `audible` message (§7.3) decide, not process audio, so each has its site, URL and title. Never the tab in front. `video: true` (its own video plays and can be seen) → `bg_watch`, and for 5 s more while the tab goes on (the next video loads); else, if `audible`, `bg_audio`. A muted tab with a visible video is watched (large videos only, §4.2.1). Browser sound no tab explains (an incognito window, another profile) is not recorded.
- **Browsers without the extension:** always `bg_audio`: nothing says whether a video plays.
- **Music** (`MUSIC_EXES`, `MUSIC_HOSTS` in `model/app.rs`): Spotify, foobar2000, AIMP, Apple Music, iTunes, YouTube Music desktop apps, MusicBee, Winamp, TIDAL, Deezer, …; music.youtube.com, open.spotify.com, soundcloud.com, … are `bg_audio` even while visible. A music video on youtube.com counts as watched; with YouTube's genre (task 7.10) "Music" can move to `bg_audio`.
- **Covered windows:** a non-browser window counts as visible while at least 10 % of it shows under the windows above it (`platform/cover.rs`); see-through (layered) overlays cover nothing. Chrome itself reports a fully covered page as hidden.
- **Stored:** the app; for tabs also title, URL and site; for other `bg_watch` windows the window title; for other `bg_audio` no title.
- Segments merge as in §3.2 (quiet for up to 3 s after the hold does not split) and are written by the same flush. They end when the user goes away, on a pause and on a clock jump.
- **Live:** the `live` event carries the background time since `settled_ms` per day (kept in the collector), so the totals tick every second, also while time is pending.
- Limit: only the default output device is heard (browser tabs are heard on any).

## 4. Activity state machine

### 4.1 States

| State | Meaning |
| --- | --- |
| `active` | input within the threshold (provisional until confirmed, see 4.3) |
| `passive` | no input for ≥ threshold, but a passive signal allowed by the app's policy is present (audio, fullscreen, mic, or a video playing in a visible browser tab, §4.2.1), and the last input is at most the passive cap ago |
| `afk` | no input for ≥ threshold and no allowed passive signal, or the passive cap is exceeded |
| `away` | locked, asleep, shut down, or console disconnected |

### 4.2 Thresholds and passive policy

Resolution order for the focused app: per-app setting → app kind default → global default.

| Kind | AFK threshold (default) | Passive policy (default) |
| --- | --- | --- |
| global / `app` | 180 s | `all` (audio, fullscreen, mic, video) |
| `browser` | 300 s | `all` (tab audio when the extension is connected) |
| `game` | 60 s | `mic_only` (mic, video) |

- Allowed range is 30–1800 s, for the settings (`afk.default_s`, `afk.browser_s`, `afk.game_s`) and per-app values (`apps.afk_threshold_s`, `apps.passive_policy`; NULL inherits from the kind). The desktop (no app) uses the global threshold.
- The collector reads the rules again at every flush, so a change takes effect within 10 s. Stored states are not rewritten.
- Game rule: a focused game playing audio or running fullscreen with no input is **AFK**, not passive. Only an active call (mic) makes it `passive`, so "played" time is `active` only.
- App kind (`apps.kind`) is automatic unless the user set it (`kind_manual = 1`); nothing automatic ever overrides a manual kind.
  - `browser`: a built-in exe list (chrome, msedge, brave, vivaldi, opera, chromium).
  - `game`: a built-in exe list for games outside library folders (`aion2.exe`, Battle.net games such as `wow.exe`), or an exe whose path is inside a game library folder: `\steamapps\common\`, `\Epic Games\`, `\GOG Galaxy\Games\`, `\GOG Games\`, `\EA Games\`, `\Ubisoft Game Launcher\games\`, `\Riot Games\`, `\XboxGames\` (case-insensitive). Also when the app's category is under the root `Games` (phase 7).
  - **Known non-game tools stay `app`** even inside a library folder: launchers (`\Epic Games\Launcher\`, `\Riot Games\Riot Client\`), tools installed through Steam (Wallpaper Engine, SteamVR, Soundpad, Lossless Scaling, Blender, fpsVR, OVR Advanced Settings, Steamworks Shared) and `\_CommonRedist\` installers, matched by folder or by exe name (`wallpaper64.exe`, `vrmonitor.exe`, `soundpad.exe`, …). The built-in game exe list wins over this.
  - `app`: everything else. `system` is only set by hand.
  - Detection runs when an app is first recorded, when its path changes, and on every database open. On open it upgrades automatic `app` kinds (so apps recorded before a rule existed pick it up) and turns automatic `game` kinds of known tools back into `app`. It never changes a manual kind. The lists live in `browsers.rs` (`BROWSERS`) and `model/app.rs` (`GAME_EXES`, `GAME_DIRS`, `NON_GAME_DIRS`, `NON_GAME_EXES`). Migration 002 (browsers) predates this and is kept.
  - **Manual override:** `app_set_kind(id, kind)` stores the kind with `kind_manual = 1`; `kind: null` hands the app back to detection. The Settings UI is the Apps card (§9.7).
- Policy values: `all | mic_only | none`. A playing video (§4.2.1) counts under `all` and `mic_only` (it is never the focused game's own), not under `none`.

### 4.2.1 Video and the passive cap (owner rule, task 5.4)

- **Playing video → passive.** No input, and a video is playing (not paused, not ended) in a visible tab of a non-minimized window. Fullscreen is not required, a muted video counts (if it is large, see below), and the window need not be the focused one (a video on monitor 2 while the editor has the focus): the main segment stays the focused app's, in state `passive`. The threshold is the **focused** app's (180 s for most apps, whatever the browser's is); until then the time is pending and shown as active. The video's tab is recorded as `bg_watch` at once (§3.3).
- **Paused or ended, no input → normal AFK.** So for a focused browser tab the extension reports (or an incognito window it reports), fullscreen does not count: a paused fullscreen video is AFK. The tab's own `audible` still counts (music without a video). Without extension data nothing says whether a video plays, so process audio and fullscreen count as for other apps.
- **Detection** (extension, `video.js`, a content script in every page and frame): an HTML `<video>` with `!paused && !ended` and data to show, in a document whose `visibilityState` is `visible`. Chrome reports a page as hidden when its tab is in the background, its window is minimized, or its window is completely covered by others, so none of those count. Not seen: videos inside shadow DOM (e.g. Reddit's player; with sound they still count as audio in the focused tab), and picture-in-picture of a hidden tab.
- **Pages already open** (task 5.4.1): Chrome runs content scripts only in pages loaded after the extension, so the service worker also runs `video.js` (`chrome.scripting`) in every open web page when it starts (install, update, reload, browser start). The newer copy in a page replaces the older one, and reports a video that already plays. No page reload is needed. When a tab is shown or starts to play sound, the service worker also asks its `video.js` whether it runs and runs it again if nothing answers (task 5.6.1).
- The app keeps `playing: true` until `playing: false` or a disconnect (the message is not repeated), plus 5 s (as audio, §2.4), so a short gap between two videos does not split the time.
- **Silent videos must be large** (owner rule, task 5.4.1), so small autoplay ads and GIF loops do not keep time passive. Silent: muted, volume 0, or no sound decoded (no sound track). Large: at least 30 % of the viewport, or at least 400,000 CSS px (about 854×480: a normal player is under 30 % of a 1440p or 4K screen). In a frame the browser window is the measure, not the frame. A video with sound counts at any size. Checked again every 5 s while a video plays. A large silent loop (e.g. a page's background video) still counts; the cap below bounds it.
- **Passive cap:** when the last input is more than N hours ago, idle time is `afk` whatever the signals (all of them, also mic and audio). Setting `afk.passive_cap_h` (whole hours 1–24, default 3; Settings → Tracking), applied at once. Time before the cap stays `passive`; it is not rewritten.

### 4.3 Transitions (per tick)

```
input_ms   = max(last_input_ms, last_gamepad_ms)
idle       = now - input_ms
T          = threshold(focused app)
signal     = passive signal allowed by policy(focused app); none if idle > passive cap

away events:   lock | suspend | console disconnect | end session  → state = away (reason)
               unlock | resume                                    → input_ms := now; leave away
if state == away:            emit away sample; return
if idle < T:                 state = active (sample is *pending*: recorded as active, remembered with its signal flag)
if idle >= T (crossing tick): RESOLVE pending: every pending run in (input_ms, now] becomes
                                 passive if its signal flag was set, else afk  (retroactive rewrite)
                             clear pending
if idle >= T (after crossing): state = signal ? passive : afk   (also if T grows with a focus change: only input ends idle)
new input (input_ms advanced): pending is confirmed active (dropped from memory); new pending window starts
```

- **Pending buffer.** An in-memory run-length list `[(start, end, SampleKey, signal)]` covering `(input_ms, now]`, at most `T_max = 1800` entries, usually a few.
- **Retroactive rewrite.** On the crossing tick the writer runs one transaction: trim or split every `main` segment overlapping `(input_ms, now]`, then insert the reclassified runs. Pending samples are written immediately as `active` so the live UI is correct in the common case. Only the time the pending runs cover is rewritten: gaps between runs and time before the oldest kept run (buffer full, or the tracker started while already idle) stay as stored. Input confirms the time before `input_ms`; a run that contains `input_ms` keeps only its part after it.
- Under-threshold reading or watching counts as `active` if input resumes before `T`.
- **Overlapping away causes.** Lock, sleep and disconnect are tracked as separate flags, each cleared only by its own leave event: unlock clears lock and disconnect, resume clears sleep, connect clears disconnect. End session is final. The user is away while any flag is set; the reason is the strongest one set: `shutdown > sleep > disconnect > lock`. So lock → sleep → resume → unlock gives `away/lock`, `away/sleep`, `away/lock` segments, and resuming onto the lock screen stays away until the unlock.
- **Away boundaries** are the event times: going away cuts the open segment at the event and opens an `away` segment there; heartbeats while away (the sampler keeps running) extend it; a reason change switches segments at the event; leaving away ends the `away` segment at the event, even across a sleep with no heartbeats (`[suspend, resume]`). Leaving away counts as input at the event time (`input_ms := max(input_ms, event)` from then on).
- Events and heartbeats share the collector's channel. A heartbeat whose monotonic time is before the latest event's was sampled before it and is dropped.
- Away segments get `app_id = NULL`. A lock while idle does **not** reclassify pending time as AFK. Pending is resolved as `active` at the lock moment if `idle < T`.
- Only physical keyboard/mouse input (and gamepad) counts as input: injected or synthetic input is filtered out (§2.2.1). Its known limits (remote desktop tools and the on-screen keyboard do not count; touch and pen are not registered; synthetic input counts while an elevated window is in front of a non-elevated tracker) are in §2.2.1; an opt-in exception list is task 7.11.

### 4.4 Required unit tests (minimum)

The collector and state machine are pure. Tests feed scripted heartbeats with a fake clock and assert the resulting segment list.

1. Steady input on one window, 10 min → 1 active segment of 600 s.
2. Title change mid-way → 2 segments, contiguous.
3. Gap of 2 s → merged; gap of 4 s → split; gap of 90 s without event → `away(unknown)` inserted.
4. No input for 200 s, T = 180, no signals → active up to `input_ms`, AFK from `input_ms` to now (retroactive).
5. Same, with audio throughout in a non-game app → passive retroactively.
6. Game focused, audio + fullscreen, no input → AFK after 60 s, retroactive from the last input.
7. Game, mic active, no input → passive.
8. Input resumes at 170 s (T = 180) → whole stretch active.
9. Focus stolen by a popup during the pending window → both apps' pending runs reclassified.
10. Lock at idle 100 s → active until lock, then away; unlock → active.
11. Suspend/resume → away segment `[suspend, resume]`.
12. Wall-clock jump → segment closed, no negative durations.
13. Per-app threshold override beats kind default.
14. Background layer does not alter main segments, and goes on through pending, passive and AFK time.
15. Invariant: no overlapping `main` segments after any sequence (property test with `proptest`).
16. No input, video playing (no audio, not fullscreen), browser or another app focused → passive; also with a game focused.
17. Video paused, no input, fullscreen browser tab → AFK.
18. Passive longer than the cap since the last input → AFK from the cap on; new input → active.

## 5. Data model (SQLite)

Connection setup: `journal_mode=WAL`, `synchronous=NORMAL`, `foreign_keys=ON`, `busy_timeout=2000`.

Migrations: `PRAGMA user_version`, embedded SQL files run in order inside a transaction.

Times are UTC epoch **milliseconds** (`INTEGER`). The database file is `%LOCALAPPDATA%\com.activitytracker.app\tracker.db` (Tauri `app_local_data_dir`; dev: `com.activitytracker.app.dev`, §0).

```sql
-- Dictionary tables (dedupe repeated strings)
CREATE TABLE apps (
  id            INTEGER PRIMARY KEY,
  exe_name      TEXT NOT NULL UNIQUE,          -- lowercase, e.g. 'chrome.exe'
  exe_path      TEXT,                          -- last seen full path
  display_name  TEXT,                          -- FileDescription, or user override
  kind          TEXT NOT NULL DEFAULT 'app' CHECK (kind IN ('app','browser','game','system')),
  kind_manual   INTEGER NOT NULL DEFAULT 0,
  afk_threshold_s INTEGER,                     -- NULL = inherit
  passive_policy  TEXT CHECK (passive_policy IN ('all','mic_only','none')),
  first_seen_ms INTEGER NOT NULL
);
CREATE TABLE titles (id INTEGER PRIMARY KEY, text TEXT NOT NULL UNIQUE);
CREATE TABLE sites  (id INTEGER PRIMARY KEY, domain TEXT NOT NULL UNIQUE);   -- registrable host, lowercase, no 'www.'
CREATE TABLE urls (
  id      INTEGER PRIMARY KEY,
  site_id INTEGER NOT NULL REFERENCES sites(id),
  url     TEXT NOT NULL UNIQUE                -- normalized, see 5.1
);

-- Categories
CREATE TABLE categories (
  id        INTEGER PRIMARY KEY,
  parent_id INTEGER REFERENCES categories(id) ON DELETE CASCADE,
  name      TEXT NOT NULL,
  color     TEXT NOT NULL,                     -- '#rrggbb'
  rating    TEXT NOT NULL DEFAULT 'neutral' CHECK (rating IN ('productive','neutral','wasting')),
  sort      INTEGER NOT NULL DEFAULT 0,
  UNIQUE (parent_id, name)
);
CREATE TABLE category_rules (
  id          INTEGER PRIMARY KEY,
  category_id INTEGER NOT NULL REFERENCES categories(id) ON DELETE CASCADE,
  match_type  TEXT NOT NULL CHECK (match_type IN ('app','domain','url_prefix','title')),
  pattern     TEXT NOT NULL,                   -- app: exe name; domain: 'youtube.com' or '*.reddit.com'; title: keyword (case-insensitive)
  priority    INTEGER NOT NULL DEFAULT 0,
  enabled     INTEGER NOT NULL DEFAULT 1
);

-- Privacy
CREATE TABLE aliases (
  id          INTEGER PRIMARY KEY,
  name        TEXT NOT NULL UNIQUE,            -- 'Reading', 'Project B'
  category_id INTEGER REFERENCES categories(id) ON DELETE SET NULL
);
CREATE TABLE privacy_rules (
  id              INTEGER PRIMARY KEY,
  match_type      TEXT NOT NULL CHECK (match_type IN ('app','domain','url','title')),
  pattern_enc     BLOB NOT NULL,               -- DPAPI-encrypted UTF-8 pattern (see 6.4)
  level           TEXT NOT NULL CHECK (level IN ('alias','ignore')),
  alias_id        INTEGER REFERENCES aliases(id) ON DELETE RESTRICT,
  record_duration INTEGER NOT NULL DEFAULT 0,  -- ignore only: keep a 'Private time' segment
  created_ms      INTEGER NOT NULL,
  CHECK ((level = 'alias') = (alias_id IS NOT NULL))
);

-- Segments
CREATE TABLE segments (
  id              INTEGER PRIMARY KEY,
  start_ms        INTEGER NOT NULL,
  end_ms          INTEGER NOT NULL CHECK (end_ms >= start_ms),
  layer           TEXT NOT NULL DEFAULT 'main' CHECK (layer IN ('main','bg_watch','bg_audio')),
  state           TEXT NOT NULL CHECK (state IN ('active','passive','afk','away')),
  app_id          INTEGER REFERENCES apps(id),
  title_id        INTEGER REFERENCES titles(id),
  url_id          INTEGER REFERENCES urls(id),
  site_id         INTEGER REFERENCES sites(id),      -- denormalized from url for fast "top sites"
  alias_id        INTEGER REFERENCES aliases(id),
  addr_hash       TEXT,                              -- hex salted SHA-256, alias segments only
  private         INTEGER NOT NULL DEFAULT 0,        -- 1 = 'Private time' (ignore + record_duration, or private mode)
  passive_reason  INTEGER NOT NULL DEFAULT 0,        -- bit flags: 1 audio, 2 fullscreen, 4 mic, 8 video
  away_reason     TEXT CHECK (away_reason IN ('lock','sleep','shutdown','disconnect','unknown')),
  category_id     INTEGER REFERENCES categories(id) ON DELETE SET NULL,
  category_manual INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX seg_start  ON segments(start_ms);
CREATE INDEX seg_layer_start ON segments(layer, start_ms);
CREATE INDEX seg_layer_end ON segments(layer, end_ms, start_ms);   -- migration 003: range queries, named with INDEXED BY
CREATE INDEX seg_app    ON segments(app_id, start_ms);
CREATE INDEX seg_site   ON segments(site_id, start_ms);

CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);   -- JSON values
```

Later migration (task 7.10, page genre, §7.6):

```sql
CREATE TABLE genres (id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE);  -- as the site reports it, e.g. 'Music'
ALTER TABLE urls ADD COLUMN genre_id INTEGER REFERENCES genres(id);       -- latest genre seen for this URL
-- category_rules is rebuilt (SQLite cannot change a CHECK) with:
--   match_type IN ('app','domain','url_prefix','genre','title'); genre pattern: genre name, case-insensitive
```

Settings keys: `day_start_hour` (0–23, default 4), `afk.default_s`, `afk.browser_s`, `afk.game_s`, `afk.passive_cap_h` (1–24, default 3, §4.2.1), `ui.default_level`, `ui.block_levels` (JSON map), `pin.hash` (Argon2id PHC string), `pin.detailed_requires_pin`, `pin.failures`, `pin.locked_until_ms`, `tracking.paused_until_ms`, `tracking.private_mode`, `blacklist.apps` (JSON array; same effect as an ignore app rule without `record_duration`), `url.query_allowlist` (JSON map domain → keys), `app.last_version` (§10.1), `overlay.enabled`, `overlay.visible`, `overlay.hotkey`, `overlay.layout`, `overlay.position`, `overlay.widgets`, `overlay.opacity`, `overlay.auto_hide`, `overlay.session_rule` (`keep` default / `restart`), `overlay.session_keep_min` (1–30, default 5), `overlay.show_seconds` (default true) (§9.10), `popup.show_seconds` (default true, §7.5); the 3.11 key `overlay.items` is still read once to migrate it (§9.10).

### 5.1 URL normalization

Implemented in `web/url.rs` (task 4.5).

- Lowercase the scheme and host; strip a leading `www.`; drop the fragment, any user info and default ports (80/443; other ports are kept in the URL, not in the domain).
- Drop the query string except allowlisted keys per domain (search queries are only stored at Normal level). The final default allowlist (task 4.5.1), the keys that name one item:

  | Domain | Keys |
  | --- | --- |
  | `youtube.com` | `v`, `list` (`list` only without `v`: a video in a playlist is still that video) |
  | `google.com`, `bing.com`, `duckduckgo.com`, `search.brave.com` | `q` |
  | `yandex.ru`, `yandex.com` | `text` |
  | `news.ycombinator.com`, `steamcommunity.com` | `id` |
  | `facebook.com` | `v`, `story_fbid` |
  | `wikipedia.org` | `title` |
  | `twitch.tv` | none |

  Every other key is dropped, including tracking keys (`t`, `si`, `feature`, `utm_*`, `fbclid`, …).
- YouTube: one video is one URL however it is linked: `m.youtube.com` → `youtube.com`, `youtu.be/<id>` → `youtube.com/watch?v=<id>`; `/shorts/<id>` keeps its path (each short is its own URL). `music.youtube.com` stays its own host.
- `pnpm url-keys [days] [History file]` (devtools, not shipped) prints which query keys have many distinct values per domain in a copy of a Chromium history file, counts only, to find more item keys for the owner's sites (added to the list above, or per user via the `url.query_allowlist` setting).
- An allowlisted domain also covers its subdomains (`m.youtube.com` uses `youtube.com`'s keys; the longest listed suffix wins). The `url.query_allowlist` setting replaces the keys of the domains it lists.
- Non-http(s) schemes (`chrome://`, `file://`, `about:`) are stored as `site = '(browser)'`, and the URL (without query) is kept only for the browsers' own pages (`chrome:`, `edge:`, `brave:`, `opera:`, `vivaldi:`, `about:`). `file:`, `data:`, `blob:`, extension pages and the rest keep no URL.
- URLs longer than 2048 bytes are cut.
- The domain is the full host. "Registrable domain" grouping (eTLD+1) is done at query time with a small embedded public-suffix list.

### 5.2 Day boundaries and queries

- A "day" is `[local midnight + day_start_hour, next day same)` in the local time zone at query time.
- Queries clip segments to the range: `max(start, from)`, `min(end, to)`.
- Weeks run Monday to Sunday and months from the 1st; a multi-day range runs from the start of its first day to the start of the day after its last, so ranges tile.
- Daylight saving: a day start that falls in a skipped hour moves to the first valid local time after it; one in a repeated hour uses its first occurrence. Days can be 23 or 25 h long.
- A missing or invalid `day_start_hour` setting reads as the default, 4.
- All aggregation is SQL in `tracker-stats` and returns pre-aggregated rows to the UI. No raw segment lists are sent to the UI except for the timeline and detail views of one day.

### 5.3 Category resolution

Resolution happens at write time; precedence:

1. `category_manual` (user fix).
2. Alias's category (alias segments).
3. Rules by specificity: `url_prefix` > `genre` (the URL's genre, §7.6) > `domain` (longest suffix wins) > `title` > `app`.
4. NULL (shown as "Uncategorized").

Ties are broken by `priority` desc, then lower id.

When rules change, a background job recomputes `category_id` for all segments with `category_manual = 0 AND alias_id IS NULL`, in batches of 5,000 rows per transaction.

Seed categories:

| Root | Children | Rating |
| --- | --- | --- |
| Work | Programming, Office, Project X | productive |
| Communication | | neutral |
| Learning | | productive |
| Entertainment | Video, Social, Music | wasting |
| Games | | wasting |
| System | | neutral |

Seed rules: `code.exe`, `devenv.exe`, `idea64.exe` → Programming; `youtube.com`, `twitch.tv` → Video; `reddit.com`, `x.com` → Social; `discord.exe`, `slack.exe`, `teams.exe` → Communication; `steam.exe` → Games; genre `Music` → Music (task 7.10). Users can edit or remove all of them.

**Open (task 7.0, owner request after 4.7):** categories must be deeply customizable: the user's own categories and sub-categories, dragging apps, sites and pages into a category (which creates a rule), possibly tags alongside the one category, and custom groups. The options are written here in a design session before 7.1 starts; the owner decides. Until then this section describes the planned baseline only.

## 6. Privacy

### 6.1 Principle

Rules are evaluated **in the collector before storage**. Data that a rule hides never reaches SQLite, the log, or the UI. Making things more private never needs the PIN; revealing or loosening does.

### 6.2 Rule matching

| `match_type` | Pattern | Matches |
| --- | --- | --- |
| `url` | exact normalized URL | a single tab |
| `domain` | `reddit.com` (exact host) or `*.reddit.com` (host and all subdomains) | browser segments with that host |
| `title` | keyword, case-insensitive substring | window title or tab title, any app |
| `app` | exe name | the whole app |

Precedence is most specific first (`url` > `domain` (longest) > `title` > `app`). At equal specificity `ignore` beats `alias`.

### 6.3 What is stored per level

| Level | Normal | Alias | Ignore |
| --- | --- | --- | --- |
| `app_id` | yes | browser/app kept for `domain`/`url`/`title` rules; **NULL** for `app` rules | NULL |
| `title_id`, `url_id`, `site_id` | yes | NULL | NULL |
| `alias_id` | NULL | yes | NULL |
| `addr_hash` | NULL | `sha256(salt ‖ matched_address)`: host for domain rules, URL for url rules, exe for app rules, NULL for title rules | NULL |
| `category_id` | rules | alias's category | NULL |
| segment exists | yes | yes | only if `record_duration = 1` (`private = 1`); otherwise nothing |

- The state (active/afk/...) is always computed normally, so alias time is honest in the totals.
- Aliases apply everywhere because the real data is simply not there: dashboard, reports, tray tooltip, (later) export and notifications.
- Live state in memory (tray tooltip "now: …") uses the same filtered sample, never the raw heartbeat.
- A page genre (§7.6) is stored only on a stored URL, so only at Normal level. Alias and ignore segments have no `url_id`, and the filter drops the genre with the URL.

### 6.4 Hashing, salt and rule storage

- The salt is 32 random bytes created on first run and stored **outside the DB** in `salt.bin`, encrypted with DPAPI (`CryptProtectData`, current-user scope).
- The hash lets the app group an alias's time by real address and answer "was X ever tracked under an alias?" by re-hashing a typed address. A copied DB alone cannot be dictionary-attacked.
- `privacy_rules.pattern_enc` is DPAPI-encrypted, so the alias → real-address mapping is not readable from a copied DB file.
- **Threat model (shown in the UI help):** protects against someone browsing the dashboard and someone holding a copy of the DB. It does **not** protect against malware or an admin running as the same Windows user.

### 6.5 PIN

- 4–8 digits, hashed with Argon2id (`argon2` crate, m = 19 MiB, t = 2, p = 1), stored in `settings.pin.hash`.
- **Protected actions:** viewing, editing or deleting privacy rules and aliases' targets; switching to Detailed mode (if `pin.detailed_requires_pin`); changing or removing the PIN; turning off private mode early; (post-MVP) export.
- **Not protected:** adding an ignore or alias rule (quick-add from the extension or tray), pausing, enabling private mode.
- **Unlock session:** valid until the dashboard window closes or 5 min without UI interaction. Held in Rust memory only; commands that need it check `UnlockState`.
- **Throttling:** after 5 failures, lockout of 60 s, doubling per further failure (max 1 h), persisted in settings.
- **No PIN set:** protected actions are open, and the UI suggests setting one.

### 6.6 Other privacy controls

- **Incognito / InPrivate** (task 4.12): the extension is `"incognito": "spanning"`, so the owner can turn on "Allow in Incognito" in `chrome://extensions`. Then a focused incognito window is reported as `incognito` (never its URL, title or tab ids; incognito tabs are also left out of `audible` and the popup's URL) and the segment is stored as `app = browser`, no title, no URL, `private = 1`, labelled "Private browsing". Private time comes **only** from that report. Any browser window no fresh report explains (§7.4 rule 4) is "No site data" **without its window title** (it may be an incognito page's). Settings → Tracking shows "Allow in Incognito on/off" per browser.
- **No extension, or not connected** (task R.0.2): a browser's window title is **never stored**, with or without privacy rules; only titles of confirmed tabs are (§7.4). The UI warns "Extension not connected: browser titles not recorded" (phase 6). Applies to the Chromium browsers of §7.4; to the app, Firefox is an ordinary app with window titles (6.0, 8.11).
- **Blacklist:** `blacklist.apps`; behaves like an `ignore` app rule.
- **Pause** (15 min / 30 min / 1 h from the tray, 15 min from the sidebar, or until resumed): stored in `tracking.paused_until_ms` (the end as UTC epoch ms, or JSON `null` for until resumed; no row = not paused), so it survives a restart; a stored pause that ran out is dropped on start.
  - No samples at all: the sampler skips its tick. The open segment ends at the pause and is written at once; pending time stays `active`, as when going away. Paused time has no segments and shows as "No data" (never `away/unknown`: pause and resume count as system events for the §2.3 gap rule).
  - A timed pause ends by itself on the first tick at or after its end. Resuming counts as input, like leaving away; if the session was locked meanwhile, an `away` segment starts at the resume instead. Lock and unlock while paused store nothing.
  - The UI shows "Paused · 12 min left" or "Paused until resumed"; the tray icon turns grey with a pause badge and its tooltip names the pause.
- **Private mode** ("everything now = Private time"): all main samples become `private = 1` with no app/title/url until turned off; state is still computed.
- **Quick add:**
  - The extension's "Hide this site" offers *Ignore* or *Alias…*. It creates a `domain` rule for the current host; the alias name is chosen in the popup from existing aliases or typed new, with the neutral-name hint.
  - The tray's "Hide current app" creates an `ignore` app rule for the focused app (the one before the tray click).
  - Quick add applies from the next sample. Earlier data is not rewritten automatically; the rule dialog offers "Also remove past data for this rule", which deletes matching normal segments and needs the PIN.
- **Neutral-alias hint:** the alias name field shows placeholder examples ("Project B", "Reading") and a warning if the name contains words like secret, private, hidden or porn.

### 6.7 Privacy switched off (owner decision, planned: R.15.7)

Off removes the rules page, the "Hide…" entries and the making of new rules. **Existing rules keep working,** for new time too, and hidden names stay hidden. A rule stops only when it is deleted, which needs the PIN (§6.5) and the rules page, so privacy has to be on. There is no switch to pause a rule.

## 7. Browser integration (Native Messaging)

### 7.1 Components

```
extension (service worker) ⇄ stdio ⇄ native-host.exe ⇄ named pipe ⇄ app (pipe-server thread → collector)
```

- **Per flavour (§0):** every name below differs between prod and dev, so both can run side by side, each with its own extension, and never see each other's data.

  | | prod | dev |
  | --- | --- | --- |
  | Host name | `com.activitytracker.host` | `com.activitytracker.host.dev` |
  | Named pipe | `\\.\pipe\activity-tracker-<user SID>` | `\\.\pipe\activity-tracker-dev-<user SID>` |
  | Extension | `browser-extension/` with the prod `key` | generated copy `browser-extension-dev/` with the dev `key`, name suffixed "DEV" |
  | Data dir (host manifest, DB, logs) | `%LOCALAPPDATA%\com.activitytracker.app\` | `%LOCALAPPDATA%\com.activitytracker.app.dev\` |

- **Host manifest** at `<data dir>\native-host.json`:
  `{ "name", "description", "path": "<abs path to native-host.exe>", "type": "stdio", "allowed_origins": ["chrome-extension://<ID of this flavour>/"] }`.
- The extension ID is fixed with a `key` in `manifest.json`; prod and dev have separate keys, so separate IDs (prod `egnhcmfflkbnaklomgapkgdhcfpghbkb`, dev `fmfgnfafdjfgjmpdknnoildfbpiigbod`; a test checks the keys give the IDs in `flavour.rs`). Only the public keys are kept: unpacked loading needs nothing else; a store release gets its key from the store (P.4). The extension has no build step: `browser-extension/` is the prod extension, and `pnpm ext:dev` writes `browser-extension-dev/` (gitignored): a copy with the dev `key`, a "DEV" name and the dev host name in `flavour.js`. `pnpm tauri dev` writes it on every start (task 5.8) and says when it changed and has to be reloaded. The dev copy is loaded unpacked.
- **One `native-host.exe` for both flavours.** Chrome passes the caller's origin (`chrome-extension://<ID>/`) as the host's first argument; the host maps the prod or dev extension ID to that flavour's pipe and exits on any other origin.
- **Dev and prod side by side** (task 4.7.3): both extensions can be loaded in the same Chrome profile at once, and both trackers can run at once (separate DBs). Prod is loaded unpacked from the installed app's `browser-extension` folder (`%LOCALAPPDATA%\Activity Tracker\browser-extension\`, bundled since 0.4.0); dev from the repo's generated `browser-extension-dev/`. Each has its own fixed ID (`key`), connects only to its own host name, and its host manifest allows only its own ID, so the host maps it to its own pipe and tracker; the other flavour's tracker never sees its data. Dev is marked by its name "Activity Tracker DEV" and (task 4.9.2) a "DEV" badge on its toolbar icon (`chrome.action.setBadgeText` when `FLAVOUR === "dev"`, white on the tokens' `--accent`; `DEV_BADGE` in `lib.js`, a test keeps the color equal to the tokens). When its tracker is not running, the host keeps retrying the pipe every 5 s and the extension's popup quietly shows "Tracker not running" with "Reconnects on its own" (task 4.9.2); a missing host (flavour never started) makes `connectNative` fail, the extension reads `lastError` (no console error) and reconnects with backoff 1 s → 60 s. Nothing one flavour does affects the other.
- **Firefox:** not supported for now (task 4.0); task 8.11 adds it (its own manifest location and registry key, `allowed_extensions` instead of `allowed_origins`, MV2/MV3 differences). Nothing in the messages or the host is Chrome-specific apart from mapping the caller origin, which 8.11 extends.
- **Registration:** the app writes it idempotently on every start (and on Settings → "Re-register native host", command `browser_reregister`), to HKCU only (no admin): `Software\Google\Chrome\NativeMessagingHosts\<name>` (also read by Opera), `Software\Microsoft\Edge\…`, `Software\BraveSoftware\Brave-Browser\…`, `Software\Chromium\…`, `Software\Vivaldi\…`. The default value is the manifest path. A failure is logged and the app runs on without site data.
- **Host location:** `native-host.exe` ships next to the app (prod: bundled by `pnpm tauri build` via `tauri.bundle.conf.json`; dev: `pnpm tauri dev` builds it into `target/debug/`). The app copies it to `<data dir>\native-host\native-host-<content hash>.exe` and the manifest points to that copy, so a host still running in a browser never locks the file an update or rebuild replaces; older copies are deleted when no longer in use.
- **Pipe server:** `browser/pipe_server.rs` accepts one connection per host, sends `resync` on connect, answers `hello` / `get_status` (`browser/hub.rs`), and hands the messages on to the collector. The first pipe instance is created with `FILE_FLAG_FIRST_PIPE_INSTANCE`, so another process cannot own the name first.

### 7.2 Framing

- **Browser ⇄ host:** Chrome stdio: a 4-byte little-endian length followed by UTF-8 JSON. Host → browser messages are ≤ 1 MB.
- **Host ⇄ app:** the same framing over the flavour's pipe (§7.1). The pipe DACL allows only the current user SID.
- The host: reads one stdin frame and writes it to the pipe (and the reverse).
  - If the pipe is unavailable, it retries every 5 s and drops browser messages meanwhile. They describe current state, so nothing is lost after the resync.
  - It exits when stdin closes.
  - It writes no files and keeps no state. It never parses messages (browser-neutral, §0).
  - An unknown caller origin exits with code 2 before touching the pipe.
- Both pipe ends use overlapped I/O, so a read waiting on the peer never blocks a write on the same handle (Windows serializes I/O on synchronous handles).

### 7.3 Messages

All messages are JSON objects with `"t"` (type) and `"v": 1`. Types, framing and round-trip tests: `tracker-core/src/browser/protocol.rs` (task 4.1). Unknown fields are ignored; an unknown type, another version or bad JSON is dropped by the receiver (logged by length only).

Extension → app:

| `t` | Fields | When |
| --- | --- | --- |
| `hello` | `browser` (`chrome`/`edge`/`brave`/…, from `navigator.userAgentData`), `ext_version`, `incognito_allowed?` ("Allow in Incognito", task 4.12; toggling it reloads the extension) | on connect |
| `tab` | `ts`, `window_id`, `tab_id`, `url`, `title`, `audible`, `genre?` (§7.6) | active tab of the focused window changed: `tabs.onActivated`, `tabs.onUpdated` (url/title/audible), `windows.onFocusChanged` |
| `focus_none` | `ts` | no window of this profile is focused (`windows.onFocusChanged(WINDOW_ID_NONE)`): another app, another profile, or an incognito window it may not see. |
| `incognito` | `ts` | an incognito window of this profile is focused (needs "Allow in Incognito"; task 4.12). No URL, title or ids. |
| `audible` | `tabs: [{window_id, tab_id, url, title, audible, video, genre?}]` | the tabs that can be heard (`audible`) or whose own video plays where it can be seen (`video`), §3.3; incognito tabs are left out, muted ones are not `audible`. Sent when the list changes: `tabs.onUpdated` (sound, mute, page), a `video.js` report, a closed tab, and a check every 2 s for missed events; always after `resync` (task 5.6.1). |
| `video` | `playing` (bool) | a video started or stopped playing in any visible tab of this profile (§4.2.1), and after `resync`. Never a URL, title or ids, so incognito windows report it too. |
| `keepalive` | `ts` | every 20 s (also keeps the MV3 service worker alive while the port is open) |
| `quick_add` | `req_id`, `host`, `level` (`ignore`/`alias`), `alias_name?` | popup "Hide this site" |
| `get_aliases` | | popup, alias picker (phase 6) |
| `get_status` | `url?` | the open popup, once a second (task 4.7); the app answers with `status`. `url` (task 4.7.1): the active tab of the popup's own window; `status.site` is then that tab's registrable domain with its time today (none for browser pages), not the site in front, because the open popup has the focus |

App → extension:

| `t` | Fields | When |
| --- | --- | --- |
| `hello_ack` | `tracking` (bool), `paused_until?`, `private_mode`, `today_used_ms?`, `site?` (`{domain, today_ms}`), `app_version?`, `show_seconds` (popup durations with seconds, task 4.7.2) | after `hello` |
| `resync` | | app (re)connected to the host; the extension replies with a fresh `tab` and `audible` |
| `status` | same fields as `hello_ack` | when tracking status changes (popup shows it) |
| `quick_add_result` | `req_id`, `ok`, `error?` | after `quick_add` |
| `aliases` | `names: [string]` | on request `t:"get_aliases"`. Alias names only, never patterns. |

`site` in `status` is the popup's site: when the popup sends `get_status { url }` (task 4.7.1), it is that URL's registrable domain (eTLD+1) with its used time today (stored + live); without a URL (`hello_ack`, pushed `status`), the site of the privacy-filtered live sample in front, if any. Absent for browser pages, alias or private time, or while tracking is paused (phase 6 applies ignore and alias rules to the popup's URL too). `today_used_ms` is today's used time (stored + live), as the tray tooltip. Both are built per request (DB read + collector snapshot, ≤ 500 ms wait), so a status broadcast runs on its own thread (task 4.7).

### 7.4 Attribution of tab to window

The collector keeps `BrowserState` per connected extension instance: last `tab`, last focus event time, connected browser name. For a foreground window whose app kind is `browser`:

1. Take the extension instances whose `browser` matches the exe (`chrome.exe` → chrome, `msedge.exe` → edge, ...): one per browser profile with the extension (task 4.12).
2. If the window title starts with an instance's last tab title (the window title is `"<tab title> - <Browser name>"`), use that tab's URL/title (several match: the newest).
3. Else the newest instance whose last event claims the focus decides; `focus_none` means "not mine" and never decides for another profile's window: `incognito` → private (6.6); a tab < 2 s old (navigation in progress) or with the popup open (rule 5) → that tab; an older tab → rule 4.
4. **Only a reported incognito window is private** (tasks 4.6.2, 4.12). A window that rules 2 and 3 do not explain is **not confirmed**: "No site data" **without its window title**, never private time (task R.0.2, privacy first). The title may be an incognito page's: the `incognito` report may still be on its way (an older tab, or no tab yet, is the last report), the window may belong to a profile without the extension or be incognito with "Allow in Incognito" off (every instance reports `focus_none`), or no extension is connected at all. Settings → Tracking: "Install the extension in each Chrome profile to see its sites; turn on Allow in Incognito so private windows count as Private time." The extension reports `focus_none` only when no window of its profile is focused and no popup is open. It watches `normal`, `popup` and `devtools` windows; a focused DevTools window is sent as a `tab` with `url: devtools://devtools`, `title: DevTools` (the window title starts with it), so it counts as Browser pages. Focus events can be missed (e.g. returning to Chrome right after a reconnect), so the extension checks the focus every 2 s and sends only changes. A disconnect (extension reload) forgets the instance: not confirmed, never private.
5. **The open popup** (task 4.7.1) takes the focus: Chrome reports `WINDOW_ID_NONE` and the window in front is the popup, with another title. The extension sends no `focus_none` while a popup is open (the popup keeps a port named `popup` to the background) and re-sends the tab when it opens (a `focus_none` may already have gone out) and re-checks the focus when it closes. The app keeps the instance's last tab despite a title mismatch while the popup asked for the status within the last 2.5 s. A popup in an incognito window sends `incognito`, so incognito time never gets a tab.
6. **Browser dialogs are not private** (task 4.9.1). Native dialogs of a browser (the "Load unpacked" folder picker, Save as, print) take the focus, so the extension reports `focus_none`. The sampler reads the foreground window's class with the window (the `GetClassNameW` call it already makes for the shell check, no extra call or allocation) and sets `chromium_frame` for `Chrome_WidgetWin_1` (Chromium frames, popups and bubbles; all supported browsers use it). A browser window that is not a Chromium frame (dialogs are `#32770`) is always "not confirmed" (rule 4), never private or a tab.

- Exe → browser names: `chrome.exe` → chrome/chromium, `msedge.exe` → edge, `brave.exe` → brave, `opera.exe` → opera, `vivaldi.exe` → vivaldi/chrome/chromium (Vivaldi reports itself as Chrome), `chromium.exe` → chromium/chrome.
- A tab segment stores the app (the browser), the tab title as `title_id` (without a leading notification counter such as "(170) ", task 4.10.3: `browser/title.rs`; the Detailed lists also strip it from browser titles stored before), and `url_id` / `site_id` from §5.1, so every page and video is its own entry (task 4.5). A window that is not confirmed stores only the app. Private browsing stores the app with `private = 1`; the window title is not even written to `titles`. (The UI shows it as "Private time" until phase 6.)
- Code: `collector/browser.rs` (attribution) and `Collector::sample_key`; a steady tab is two string compares per tick (cached ids).

The extension filters nothing itself: privacy is enforced in the app, in one place. URLs, titles and genres go only through stdio and the pipe, never to the network. The extension has the permissions `tabs`, `nativeMessaging` and `scripting`, `host_permissions` for http/https pages (both only to run `video.js` in pages already open, §4.2.1), and two content scripts: `video.js` on all pages (task 5.4, §4.2.1), which only looks at whether a `<video>` is playing and tells the service worker yes or no, and one on YouTube watch pages for the genre (§7.6). They read the page and never fetch anything. Because of `video.js` (its content script and the host permissions) Chrome lists "Read and change all your data on all websites" for the extension.

### 7.5 Extension UI

- **Popup** (task 4.7, mockup `design/design-p4-popup.html`, 320 px): status *Tracking* (this site and its time today, "Today … used"), *Paused* ("Paused · 12 min left" rounded up as the tray, or "until resumed"; "Nothing is recorded") or *Tracker not running* (no port, no status, or no app message for 3 s while open; task 4.9.2). It asks the background every second (`get_status`; the app answers with `status`) and shows a pushed `status` (pause change) at once. "Hide this site" (Ignore / Alias…) is shown disabled ("coming in 0.6") until phase 6. Private mode shows with phase 6. Its styles use `tokens.css`, a copy of the app's tokens (a test keeps them equal); no remote fonts.
- No options page in the MVP.

### 7.6 Page genre (YouTube)

The genre YouTube gives a video (its category: "Music", "Gaming", "Education", …) lets category rules tell music apart from other videos on the same site.

- **Source.** A content script on `https://www.youtube.com/*` and `https://m.youtube.com/*`. The isolated-world script cannot see page variables, so a small `"world": "MAIN"` script reads the player data (`microformat.playerMicroformatRenderer.category`, from the player's current response) and passes `{video_id, genre}` to it with `window.postMessage`. It re-reads after YouTube's in-page navigation (`yt-navigate-finish`). The genre is accepted only when `video_id` equals the tab URL's `v`, so a genre from the previous video is never sent. *These are YouTube internals: the task first verifies them on the live site, and a missing value simply means no genre.*
- **Flow.** The content script sends `{video_id, genre}` to the service worker (`runtime.sendMessage`), which keeps it per tab and adds `genre` to `tab` and `audible` messages for that tab while its URL's `v` matches. A genre that arrives after the `tab` message triggers a fresh `tab` (or `audible`) message.
- **Validation.** In the app, the genre is trimmed and dropped if empty or longer than 64 characters.
- **Storage.** The genre belongs to the video, not to the visit: it is stored on the normalized URL (`urls.genre_id`, latest value wins), not in the segment key. A genre that arrives a moment late does not split the segment. The open segment's category is resolved again when it is flushed, so it picks the genre up.
- **Category rules.** Match type `genre`, pattern = genre name, case-insensitive exact match, applied only when the URL has a genre. The precedence is in §5.3.
- **Language.** If YouTube reports localized category names, rules match whatever text is stored. The rule test box (§9.5) shows a URL's stored genre, so users can see the exact text.

## 8. Statistics definitions

| Metric | Definition |
| --- | --- |
| Desktop time | `main` time, away excluded, with no app, no alias and not private: the desktop, the taskbar or a minimized window (§3.1). It is **not** in active / passive / AFK or used time, nor in any block or top list; `stats_summary` reports it apart as `desktop_ms` and the dashboard shows it next to Away. |
| Used time | **the** total everywhere (summary, blocks, top entries): `main` time in states active + passive + afk. Away and desktop time are excluded. The summary's active / passive / AFK parts and their percentages always add up to it (owner decision, task 3.5.2; there is no separate "tracked" total). |
| Played time (games) | active only |
| Open time (games) | the word the Games block uses for a game's used time ("played 1 h · open 1 h 30 min") |
| Top apps / sites / games | group by `app_id` / `site_id` (eTLD+1) / app with kind `game`; alias segments grouped by `alias_id` and shown under the alias name |
| Top entries (`stats_top`) | `main` layer, away excluded; ranked by used time, then active time, then name. Each entry reports its active, passive and AFK time and their sum, used time. Private segments form one "Private time" entry; desktop time is not listed. The **Apps** block covers apps of kind `app` or `system`; alias and private segments fall in the block of their app's kind (no app → Apps). |
| Block totals (`stats_blocks`) | `main` layer, away excluded: active, passive and AFK time and their sum (used time) per dashboard block, by the focused app's kind: **Browser** = `browser`, **Games** = `game`, **Apps** = everything else. Alias and private segments count in their app's block (no app → Apps); desktop time is in no block. Backs the Compact big numbers (§9.2). |
| Category share | used time per root category (children roll up) / total used time |
| Focus session | maximal run of consecutive active/passive `main` segments in the same category (NULL category → same app), ignoring interruptions ≤ 30 s and AFK gaps ≤ 2 min. Reported: longest, count ≥ 25 min, average. |
| Context switch | change of app (browsers: of site) between consecutive used segments, where the new one lasts ≥ 5 s. Reported per hour of used time. |
| Heatmap | 7 × 24 grid: average used minutes per weekday-hour over the range |
| Game session | run of segments of one game with gaps < 5 min; shows open, played (active), passive, afk |
| Trend | per root category: this week vs previous week, absolute and % delta |
| Background | `bg_watch` and `bg_audio` totals are shown separately, never added to used time |

## 9. UI

### 9.1 Shell

- **Tauri window:** 1100 × 720 default, min 800 × 560; dark theme for now; a light theme following the system setting comes in the polish phase (task P.2).
- **Visual design:** `docs/DESIGN.md` (tokens in `app/src/styles/tokens.css`); every UI task uses its tokens.
- **Close button** hides to the tray: the window is destroyed and the tray stays. Quit is in the tray menu only.
- **Left nav:** Dashboard, Timeline, Reports, Categories, Privacy, Settings.
- **Top bar:** range picker (Day / Week / Month, with ◀ ▶ and "Today"; weeks run Monday–Sunday; ▶ and "Today" are disabled on the range containing today; switching Day/Week/Month keeps the selected day; when `day_start_hour` is not 0, a muted "day starts at 04:00" note sits next to the date under the header title so that 02:00 belonging to the previous day does not look like a bug), detail-level switch (Compact · Intermediate · Detailed).
- **Tracking status box** at the bottom of the left nav (per the mockup): a dot and "Tracking" / "AFK" (live state) / "Paused · 12 min left" / "Paused until resumed" (Private arrives in phase 6), and a "Resume" button while paused, else a split button: "Pause 15 min" on click, and a small menu with 30 min / 1 h / until resumed (the tray's lengths). The menu opens upwards and closes on a click outside or Escape.
- Time format "3 h 20 min"; under 1 min "45 s". **Seconds** (task 4.10.1, Settings → General → "Show seconds", `dashboard.show_seconds`, default on): every duration on the dashboard shows seconds ("54 min 12 s"), in every range and every row (summary, blocks, top sites, Detailed lists); live ones tick every second. Off: whole minutes everywhere (under 1 min still "45 s"). The overlay and the popup have their own switches. Shown parts are rounded so they add up to the shown total.

### 9.2 Display modes (Dashboard)

Blocks: **Browser**, **Games**, **Apps**, plus summary cards (Active/Passive/AFK, Category shares, Day strip).

| Level | Content |
| --- | --- |
| Compact (default) | **Blocks:** one big number each: used time for Browser and Apps (the Browser block also lists its top 4 sites with bars scaled to the largest and "+ N more sites", task 4.6; stored time plus live time per site, task 4.10: the row of the site in front ticks, the others stay still); for Games, played (active) time labelled "played", with "open 4 h" beside it (owner's choice for now; configurable in P.3). **Summary cards:** a donut of category shares in %, an active / passive / AFK bar, one day strip colored by state, with desktop time in its own grey and hatched "no data" stretches (the tracker not running; the rest of today stays plain) (day range only; week shows 7 mini strips; month shows none). The strip is smoothed for display (gaps under 60 s closed, bars under 1 min absorbed by a touching neighbour); hovering anywhere shows the exact bar nearest the cursor or the no-data stretch, in a tooltip above the strip, or below it when there is no room above (the legend). "Whole day / Active hours" on the timeline card (task 4.8): Active hours fits the strip to the first to last tracked minute (any bar but away, pending included), padded 15 min and rounded out to whole hours from the day start; the week fits all seven strips to one shared span; a day without tracked time keeps the whole day. Hour labels follow the shown span (every 1 / 2 / 3 / 4 h for spans up to 6 / 12 / 18 / 24 h). The choice is kept in the dashboard's local storage (`ui.strip_fit`) until P.3 moves it into the settings store with its default. Computed in the UI from the `stats_strips` bars (display only, no stats). |
| Intermediate | each block shows its top 5 (sites, games, apps) with bars. No tabs, sessions or titles. |
| Detailed | *Lite version first (task 4.9):* plain lists with bars for the selected range, sorted by used time, top 20 per level with "show more" (20 more each time): **Browser** → sites, each expandable to its pages/videos (title + time; one row per URL, named by the title it had longest; "No site data" expands to window titles); **Apps** → apps, each expandable to window titles (title + time); **Games** → games with played / AFK. The summary and the timeline come first, then the three blocks one per row (number on top, list below). The lists show stored time up to `settled_ms` plus live time (task 4.10): only the site in front and, when open, its page in front gain time every second; other rows stay still. Seconds follow the dashboard setting (§9.1). Task 7.5 extends this view with the rest below. *Full version:* **Browser:** sites, expandable to pages/videos (titles). **Games:** sessions with open/played/passive/AFK. **Apps:** apps expandable to window titles. **Plus:** a minute-level timeline, an hour × weekday heatmap, focus sessions and context switches per hour. |

- **Background card** (task 5.7): "In the background · Not counted in used time" with the totals "Watching" (`bg_watch`) and "Listening" (`bg_audio`) of the range, last on the page at every level; hidden while both are 0. The two may cover the same time, so there is no sum. Updated every second like the other totals, also while time is pending (task 5.6.1).
- **Now highlight** (task 4.10.4, mockup `design/design-now-highlight.html`): on Today's day view the row of what is in front (site, page, app, game, alias or "Private time") is highlighted in the Browser block's top sites and in the Detailed lists; in Detailed both the parent (youtube.com) and the current child (its video) are marked (window titles have no live identity, so an app's child is not). Rust names the row in `live.now.row` / `now.page`, so the highlight does not blink at the 10 s saves. Nothing on desktop or away, or on other days and ranges.
- In Compact, clicking a block expands **only that block** one level (Compact → Intermediate → Detailed). The expansion is session-only.
- **Per-block levels:** each block has a "⋯ → Always show as …" menu that stores `ui.block_levels[block]`. The global switch sets the default for blocks without an override.
- **PIN:** Detailed has no PIN until phase 6 adds it (task 6.4); from then on, if `pin.detailed_requires_pin`, any switch to Detailed (global or block) prompts for the PIN unless the session is unlocked.
- Alias and private segments render as their alias name or "Private time" at every level. In Detailed, alias entries cannot be expanded (nothing is stored below them).

### 9.3 Timeline screen

- Day view: one horizontal strip per layer.
  - **Main strip:** colored by category, with AFK hatched grey, passive in a lighter tint and away as a gap with a label.
  - **Background strip:** thinner, below the main strip.
- Zoom from the whole day to 5 min (wheel / pinch, around the cursor); a minute grid at high zoom. Also: drag-select a range to zoom into it, presets (whole day / active hours / 6 h / 1 h) and panning (task 7.3 decides how drag-to-zoom and drag-to-select are told apart). Display smoothing scales with the zoom: zoomed in, bars get finer down to the exact segments.
- Hovering a segment shows a tooltip: app/alias, title, URL, state, duration.
- **Selecting a segment or drag-selecting a range** opens a side panel:
  - change the category: applies to the selected segments with `category_manual = 1`;
  - "create a rule from this": prefills the category rule dialog;
  - "hide this": opens the privacy rule dialog.

### 9.4 Reports

- Weekly report for the previous Monday–Sunday, in two versions:
  - **Short:** total used time, active/passive/AFK, top 3 categories with deltas vs the previous week, longest focus session, the most-used day.
  - **Detailed:** everything per block (top 10 per block, game sessions), the heatmap, context switches per day, all category trends.
- Shown in-app. On the first app open after the week ends, a tray notification says "Weekly report ready" (local notification, no network).

### 9.5 Categories screen

- Tree editor: add, rename, move (drag), color, rating.
- Rule list per category with match type and pattern, a test box ("youtube.com/watch?v=…" → which rule wins, with the URL's stored genre if any) and a "re-apply to history" progress indicator.
- **Open (task 7.0):** drag and drop of apps / sites / pages from lists onto a category (creates a rule), own sub-categories, tags and custom groups; options and decision in §5.3 first.

### 9.6 Privacy screen (PIN-gated when a PIN exists)

- Rules table (type, pattern, level, alias, record duration), add/edit/delete.
- Aliases list (name, category).
- Blacklist.
- PIN set/change/remove, "Detailed mode requires PIN" toggle.
- Threat-model help text.
- The add-rule form works **without** unlocking (more private is always allowed); the existing list is hidden until unlocked.

### 9.7 Settings screen

Sub-sections in a list on the left of the page (task 3.12), one page each; the first is open by default:

- **General:** "Start with Windows" (prod only; dev shows a note instead, task 3.8); "Show seconds" for the dashboard (task 4.10.1, default on); day start hour later (P.3).
- **Overlay** (§9.10): the enable switch, shown now, hotkey (with the "held by another app" warning), layout, widgets (on, items, order or corner), position and Move, session rule (restart on switch / keep for N min, task 3.12.1), show seconds (task 4.7.2), opacity, auto-hide; the exclusive-fullscreen note.
- **Tracking:** AFK thresholds for apps, browsers and games (seconds, saved on Enter or when the field loses the focus). **Apps** card (task 5.5): a searchable list of all seen apps, most used in the last 30 days first, 20 at a time, each with its kind ("Automatic (Game)" or set by hand), AFK threshold (empty = the default, shown as the placeholder), passive policy ("Default (…)" or its own) and "Reset". "Passive limit" (`afk.passive_cap_h`, 1–24 h, default 3; task 5.4, §4.2.1). **Browser extension** card (task 4.7, mockup `design/design-p4-settings.html`, refreshed every 2 s): one row per known browser (Chrome, Edge, Brave, Vivaldi, Opera, Chromium) with *Connected* (a message within 60 s; keepalives come every 20 s), *No messages* (connected but silent longer) or *Not connected* (the app cannot tell "not installed" from "browser closed"), with last message age and extension version, or whether the host key is registered; this flavour's extension ID; "Re-register native host" (and the last registration error); short Chrome install steps with the bundled `browser-extension` folder path when known; "Firefox is not supported yet". "Show seconds in the popup" (`popup.show_seconds`, task 4.7.2): the popup's site and today times tick with seconds while it is open (it asks every second); the change reaches an open popup at once.
- **Modules** (planned, R.15.2): one switch per module (§1.2). A module that can't run shows why, such as "needs Sound".
- **Data:** DB location and size (`data_info`).
- **About** (task R.0.8): version, the app's license (MIT) and "Show licenses": the text of `THIRD-PARTY-NOTICES.txt` (§10.1), loaded on demand.

### 9.8 Tray

- **Icon** reflects the state: tracking, paused, private, AFK (grey).
- **Tooltip:** "Today: 5 h 12 min used · now: <app or alias or Private time>". Uses the privacy-filtered live sample. Refreshed when the pointer enters the icon (no timer), from stored time up to the settled point plus the live overlay (incl. pending); "now" is Desktop or Away when nothing is in front.
- **Left click** opens the dashboard; the menu is on right click. Items of later phases (widget, private mode, hide current app) are added by their tasks. Resume is enabled only while paused; picking a Pause length while paused changes how long.
- **Menu:**
  - Open dashboard
  - Show widget
  - Pause ▸ 15 min / 30 min / 1 h / until resumed
  - Resume
  - Private mode (toggle)
  - Hide current app
  - Quit
- **Widget** (phase 7): a small frameless always-on-top window (320 × 220) near the tray, showing the Compact view of today. It closes on blur and is destroyed on close.

### 9.9 Tauri command API (Rust → TS)

All commands are typed. TS wrappers live in `app/src/api/`.

- Stats commands take a `range`: `{kind: "ms", from_ms, to_ms}`, or `{kind: "day" | "week" | "month", day}` with a `DayKey` (`"YYYY-MM-DD"`), which Rust resolves in the local zone with `day_start_hour` (§5.2). Results carry the resolved `range`. `stats_current_day()` returns today's `DayKey`. `settings_get()` returns `{day_start_hour, show_seconds, passive_cap_h, afk: {default_s, browser_s, game_s}}` for now (`settings_set_show_seconds(on)`, task 4.10.1; `settings_set_passive_cap(hours)`; `settings_set_afk(afk)`); more keys arrive with the Settings screen.
- `stats_top` takes `block` (`"browser"`, `"games"` or `"apps"`) and `limit` ≤ 500; it returns `{range, entries, total}` (`total`: entries before the limit, for "+ N more"), each entry with a `key` tagged by `type` (`app`/`alias` with an `id`, `private`; Browser block: `site` with a `domain` (eTLD+1, or `(browser)` for browser pages) and `no_site` for browser time without extension data), `name`, `exe_name` and `{active_ms, passive_ms, afk_ms, used_ms}`. Sites are grouped by registrable domain in Rust (`web/psl.rs`, an embedded public-suffix subset). `stats_summary` returns `{range, active_ms, passive_ms, afk_ms, away_ms, desktop_ms, used_ms}`.
- `stats_block_detail(range, block, key, limit)` (task 4.9) takes a top entry's `key` as `stats_top` returns it and `limit` ≤ 500; it returns `{range, entries, total}`, each entry `{title, url, active_ms, passive_ms, afk_ms, used_ms}`: for a `site`, its pages (one per normalized URL across the domain's hosts, `title` the one it had for the most time); for an `app` or `no_site`, window titles (`url` null); `title` is null when none was stored. Alias and private keys have no entries (nothing is stored below them). Same ordering as `stats_top`.
- `stats_blocks(range)` returns `{range, browser, games, apps}`, each `{active_ms, passive_ms, afk_ms, used_ms}` (§8 block totals; `used_ms` is their sum).
- `stats_background(range)` returns `{range, watch_ms, audio_ms}` (§8 Background; clipped to the range; no `until_ms`, as background time is never rewritten).
- `stats_strips(range)` returns `{range, days}`: one entry per day overlapping the range (at most 31), each `{day, range, bars}` with the day's full range and its `main`-layer bars `{start_ms, end_ms, state}`, clipped to the requested range. Adjacent segments of the same state up to 1 s apart are merged into one bar. `state` is `active`/`passive`/`afk`/`away`, or `desktop` for non-away time without an app, alias or private flag (§8: not used time); time with no segment has no bar.
- `stats_summary`, `stats_blocks`, `stats_top`, `stats_block_detail` and `stats_strips` take an optional `until_ms` (TS: `untilMs`): only stored time before it is counted; the result's `range` stays whole.
- **Live updates** (task 3.5.1): while a window exists, the app sends a `live` event every second (none while no window exists; the log records when sending starts and stops, with the count). Payload: `{settled_ms, now_ms, days, now}`.
  - `settled_ms`: stored `main` time before it is final. It is the end of what is written, or the start of the pending time once that has lasted 10 s (pending time is stored as `active` and may still be rewritten as AFK, §4.3). Shorter pending time counts as active.
  - `days`: the live time from `settled_ms` on, aggregated in Rust per day `{day, range, summary, blocks, bars}`: per-state totals `{active_ms, passive_ms, afk_ms, pending_ms, away_ms, desktop_ms}` for the summary and each block, and strip bars whose `state` may be `pending`.
  - `now`: `{label, site, state, since_ms, pending_since_ms}`; `label` is `{type: app|alias, name}`, `private`, `desktop` or `{type: away, reason}`. Privacy-filtered: names only, never titles or URLs; private time names no app and an alias never names the app behind it. `site` (task 4.6.1): with a browser in front under its own name (`app` label), the tab's registrable domain (eTLD+1), else `null`: never for alias, private, browser pages (`(browser)`) or time without extension data. The session (`since_ms`) is the browser's, so it does not restart on a tab switch. The Now bar shows "Google Chrome · youtube.com"; the overlay widgets show the same text (their `site` field follows the app item).
  - **Row in front** (task 4.10.4): `now.row` is `{block, key}` with `key` as the UI keys top entries (`app:3`, `alias:2`, `private`, `site:youtube.com`, `no_site`; ids and domains only), `null` for desktop and away; `now.page` is the URL of the page in front, only while Detailed is shown (`live_set_detail`) and never for alias or private time.
  - **Sites and pages** (task 4.10): each day also has `sites` and `pages`, lists of `{key, used_ms, current}` with the live time (pending included) of the Browser block's sites (`key`: registrable domain, or `(browser)`) and of their pages (`key`: the normalized URL, as `stats_block_detail` returns it). `current` marks the site / page in front, whose row ticks. Only tab time counts: none for alias, private or "no extension data" time. `pages` is filled only while the dashboard shows Detailed: it calls `live_set_detail(on)` when the level changes (and `false` when it unmounts; a new window starts without pages). The UI adds a row's live time to its stored time under the same rule as the totals (stored up to `settled_ms` + live; while a list's re-query after a flush is in flight it keeps the last live event that fitted it), without re-sorting. The popup (`get_status` every second while it is open) and the overlay's site line already count stored + live site time (`stats::site_today`), so they tick with seconds when "Show seconds" is on.
  - The dashboard shows stats queried with `until_ms = settled_ms` plus `days`. It re-queries only when `settled_ms` moves (each 10 s flush, or when pending time starts or ends) and keeps the last combined result while a re-query is in flight, so nothing is counted twice or dropped. A past range (ending at or before `settled_ms`) is queried without `until_ms` and never re-queried for it. Without events for 5 s the dashboard polls every 10 s without `until_ms`. Used time shown live includes pending time, as its own greyed part.
- Errors are a serialized `{code, message}` enum; codes `invalid_argument`, `db`, `internal`. Messages never contain titles, URLs or patterns. The TS wrappers reject with an `ApiError` carrying the code.

| Group | Commands |
| --- | --- |
| Stats | `stats_summary(range)`, `stats_blocks(range)`, `stats_background(range)`, `stats_top(range, block, limit)`, `stats_strips(range)`, `stats_current_day()`, `stats_block_detail(range, block, key)`, `stats_timeline(day)`, `stats_heatmap(range)`, `stats_focus(range)`, `report_weekly(week, version)` |
| Edit | `segments_set_category(ids, category_id)`, `segments_set_category_range(from, to, category_id)` |
| Categories | `categories_list/create/update/delete`, `category_rules_*`, `category_rule_test(input)` |
| Privacy | `privacy_rules_list` 🔒, `privacy_rule_add`, `privacy_rule_update` 🔒, `privacy_rule_delete` 🔒, `aliases_*`, `privacy_purge_past(rule_id)` 🔒 |
| PIN | `pin_status`, `pin_set` (🔒 if set), `pin_unlock(pin)`, `pin_lock` |
| Tracking | `tracking_status` (`{paused, paused_until_ms}`, the latter `null` until resumed; the `tracking` event carries the same on every change, including a pause running out), `tracking_pause(minutes?)` (1–1440, `null` = until resumed), `tracking_resume`, `private_mode_set(on)` (🔒 to turn off), `hide_current_app` |
| Settings | `settings_get`, `settings_set(key, value)`, `settings_set_afk(afk)`, `apps_list`, `app_set_kind(id, kind or null)`, `app_update(id, threshold_s or null, policy or null)` (`null` inherits) |
| Live | `live_set_detail(on)` (task 4.10: page live time in the `live` event while Detailed is shown), `live_now()` (task 4.10.1: the `live` payload at once, or `null`; asked for when the window opens, gets the focus or becomes visible, so the time not yet saved shows without waiting for the next event) |
| Overlay, data | `overlay_get`, `overlay_set(settings)`, `overlay_move_start`, `overlay_move_end(save)` (§9.10); `data_info` (`{db_path, db_bytes, version}`, §9.7) |
| Browser | `browser_set_popup_seconds(on)` (task 4.7.2), `browser_status` (`{extension_id, app_version, popup_show_seconds, browsers: [{id, name, state: connected/no_messages/not_connected, ext_version, last_message_ms, host_registered}], register_error, extension_dir}`), `browser_reregister` (task 4.7) |

🔒 = requires an unlocked PIN session (when a PIN is set).

### 9.10 Overlay (tasks 3.11, 3.12, 3.12.1, 4.7.1, 4.7.2)

Small always-on-top panels over whatever is in front (any app, not only games) with the current app and today's time, made of widgets (task 3.12; mockup `docs/design/design-overlay.html`). (Owner change after 0.3.0: it was planned as an in-game overlay.)

- **No injection, ever.** The overlay is an ordinary top-level window of the app. Nothing is injected into, hooked in or read from other processes (no DLLs, no graphics-API hooks, no memory reads): anti-cheat systems treat those as cheats.
- **Width** (task 4.7.1): panels are 236 px wide at least and grow with long names up to 300 px (`--overlay-panel-min/max`; the window is 300 px wide and the rest is transparent); panels of one window share the widest width, the pill keeps its own. Text that still does not fit is cut with "…" in this order: the app name first (down to 3 characters), then the site; times never.
- **Labels** (task 4.7.2): every time line says whose time it is: today's total "Used today · 32 min · AFK 0 s" (Card; Blocks footer "Used today · 32 min"; "All apps" until task 4.10.2: it is the dashboard's Used today, not its Apps block), the app-today line "Chrome · 8 min · AFK 0 s" (games "Aion 2 · played 2 h 5 min · AFK 3 min"), the site line "youtube.com · 7 min". App names drop a vendor prefix in the overlay (Google, Microsoft, Mozilla, Adobe, Apple: "Google Chrome" → "Chrome"); aliases keep their name.
- **Seconds** (task 4.7.2, `overlay.show_seconds`, default on): all overlay durations show seconds and tick with the once-a-second event; off: whole minutes. The session clock always has seconds.
- **Windows:** one Tauri window per panel: `overlay` in Combined layout, `overlay-pill` / `overlay-card` / `overlay-blocks` in Separate layout. Each is transparent, without decorations or shadow, always on top, not in the taskbar, and sized from its widgets' turned-on items (logical px, scaled per monitor). Rows that come and go (the app-today line and its site line) keep their room, so a window does not resize as apps change; the empty part is transparent. Panels hug the corner side of their window. Every window **never takes focus** (created without activation and `WS_EX_NOACTIVATE`) and is **click-through** (`set_ignore_cursor_events(true)`), except in Move mode.
- **Why one small window per panel** (task 3.12, measured in `docs/PERF.md`): each extra window costs one WebView2 renderer (~17–20 MB, release), and the rest is shared. One full-screen transparent click-through window holding all panels would save that, but it covers the whole game, so the compositor blends a full-screen layer into every frame. It also needs one such window per monitor (with mixed DPI), and in Move mode, or if click-through ever failed, it would block input on the whole screen. Small windows keep the overlay's footprint to the panels themselves.
- **Fullscreen:** works over windowed and borderless-windowed apps and games. **Exclusive fullscreen is not supported in v1:** the game owns the display there and topmost windows are not drawn over it. Settings says so and suggests borderless mode (the README too, once P.4 writes it). A later option for exclusive fullscreen is an Xbox Game Bar widget (task 8.10).
- **Enable switch:** `overlay.enabled` (default off). Off: no window, no hotkey registered, no overlay work at all. On: the hotkey is registered and the overlay starts shown or hidden as it was last (`overlay.visible`, default on).
- **Hotkey:** global, configurable (`overlay.hotkey`, default `Ctrl+Shift+O`; `tauri-plugin-global-shortcut`); it toggles `overlay.visible`. If registering fails (another app holds the shortcut), Settings shows a warning with the shortcut and the overlay can still be toggled from Settings; it is not retried until the hotkey or the switch changes. A changed hotkey is applied at once (old one unregistered first).
- **Widgets** (`overlay.widgets`), any combination on (default: only B), each with its own item toggles:
  - **A `pill`, Mini pill:** one line: `app` (dot in the state color + name; with a browser's site shown, the site replaces the browser name so the site is never cut, task 4.10.2), `session` (session time), `afk` (AFK during this session).
  - **B `card`, Card:** `state` (header: dot, name, state badge), `session` (session time, big), `bar` (today's active / passive / AFK / pending bar, all apps), `today` (today's used and AFK), `app_today` (the app-today line and, with a browser in front, its site line; see Content below; `game` before task 3.12.1).
  - **C `blocks`, Blocks:** `app` (header: name and session time), `browser`, `games`, `apps` (today's used time per block with bars scaled to the largest, as in Compact), `today` (today's used, footer). (A D "Categories" widget follows in task 7.12.)
  - **Session:** the time of the app in front (or alias / private time) since its session started, under the session rule below (default: a break of up to 5 min in another app does not restart it; AFK never does; Away always does). Its AFK is that identity's AFK time in the session. Shown as a compact clock (task 4.10.5): `0:22`, `12:05`, and hours only from the first hour on (`1:02:33`), in every widget; other durations as elsewhere (§9.1). Desktop and Away show as such, without a session.
- **Layout** (`overlay.layout`): `combined` (default: the widgets that are on, stacked in `overlay.widgets.order` in one panel with an 8 px gap, placed and moved together by `overlay.position`; repeated rows show once (task 4.7.2): the header and session (pill `app`/`session`/`afk`, card `state`/`session`, blocks `app`) only in the first widget that has them on, today's total (card / blocks `today`) only in the first; later widgets leave those rows out, and a widget left with nothing is not shown; `Widgets::combined`) or `separate` (each widget its own panel and window, placed by its own `position`; widgets that share a corner preset are stacked at that corner in `order`).
- **Position:** a corner preset (`top_left` / `top_right` / `bottom_left` / `bottom_right`, default `top_right`, 16 px from the work area edges of the monitor the window in front is on) or a custom position saved by Move mode: the monitor (by device name) and the window's top-left offset in physical px from that monitor's work area. A custom position is used on its monitor; if that monitor is gone, it falls back to the primary monitor; in both cases it is clamped so the whole panel is on the work area (e.g. after a resolution change). Combined uses `overlay.position`; Separate uses each widget's `position`.
- **Move mode** (a "Move" button in Settings): every panel that is on is shown, becomes interactive (not click-through, may take focus) with a visible frame and a Done / Cancel bar, and can be dragged anywhere. "Done" on any panel (or Esc) saves the custom position of every panel (Combined: the one panel; Separate: each widget) and makes them click-through again; "Cancel" keeps the old positions. A corner preset picked in Settings replaces a custom position.
- **Content** is privacy-filtered like the tray: an alias or "Private time" replaces the app name; never titles or URLs. The **app-today line** (Card item `app_today`, task 3.12.1; stored as `game` before, still read) shows what is in front and its time today, with the labels from "Labels" (task 4.7.2): "Chrome · 8 min · AFK 0 s"; a `game`-kind app under its own name shows "Aion 2 · played 2 h 5 min · AFK 3 min"; an alias or "Private time" shows its own name and only its own time (never the app behind it). With a browser in front, a second line shows the site from 4.6.1 with its used time today ("youtube.com · 7 min", with the site badge). Today's total is "Used today · …". None on Desktop or Away.
- **Totals agree** (task 4.10.2, test `overlay_popup_and_dashboard_totals_agree`): Used today, the Browser block and a site's time come from the same queries everywhere: stored time up to `settled_ms` plus the snapshot's live time, pending included, away, desktop, alias and private time excluded from sites. For one snapshot the overlay, the popup and the dashboard give equal numbers. They can still differ: (1) by up to a second, as the popup asks with its own snapshot and the dashboard keeps its last result for a tick while a re-query after a save is in flight; (2) by rounding: with seconds off each floors to whole minutes, and the switches are separate (dashboard, overlay, popup); (3) the popup names the site of its own tab, which can be another site than the one the overlay shows; (4) right after the day starts (`day_start_hour`), the dashboard keeps showing the old day until it notices (within 60 s), the overlay and popup switch at once; (5) without live events (the event bridge down) the dashboard polls stored time only, without the last <10 s.
- **Session rule** (task 3.12.1, Settings → Overlay; `overlay.session_rule`, `overlay.session_keep_min`): *Restart on switch*: any other app (alias, private time or desktop) in front restarts the session. *Keep for N min* (default, N = 5, 1–30): the session of an app continues if the same app (identity: app, alias, private flag) comes back within N minutes (A → B → A continues A's session; the boundary is inclusive); a longer break, or any Away, restarts it. Desktop counts as another app; AFK never restarts it. The session clock and its AFK are that identity's time since the session start (the other apps' time in between is not counted). The collector keeps per identity a short chain of breaks since the last Away (`LiveSnapshot.session`), so N applies without restarting anything. The dashboard's Now bar keeps "time since it came to the front". Numbers come from Rust (stored totals up to the settled point plus the live event, §3.2, task 3.5.1), never computed from raw segments in the UI. Each window gets only its own widgets' data. The overlay counts as an open window for the emitter.
- **Migration from 3.11:** while `overlay.widgets` is unset, the 3.11 `overlay.items` turn into widget B with `app` → `state` + `session`, `used` → `today`, `active` → `bar`, `afk` → `today`, `game` → `app_today`.
- **Opacity:** `overlay.opacity`, 30–100 %, default 85 %. It fades the panel, not the text.
- **Auto-hide:** `overlay.auto_hide`: `off` (default) or `games` (shown only while a `game`-kind app is in front; it hides when another app comes to the front and comes back with a game, if visible is on). Move mode ignores auto-hide.
- **Stored totals** (task R.0.7) are kept between the ticks (`overlay::StoredCache`) and queried again only when the settled point moves (about every 10 s), the app or site in front changes, or another connection wrote to the database (`PRAGMA data_version`), so a changed app kind shows at once.
- **Commands:** `overlay_get` (settings, hotkey warning, Move mode), `overlay_set(settings)` (validated, stored and applied at once), `overlay_move_start`, `overlay_move_end(save)`. Events: `overlay` (content, to each overlay window with its own widgets, once a second; each window listens on itself, not globally, and the `overlay` capability covers the labels `overlay` and `overlay-*`) and `overlay-changed` (to the dashboard when the hotkey or Move mode changed something).
- **Settings:** the Overlay page of Settings (§9.7) with all of the above: the switch, shown now, hotkey, layout, the widgets (on, items, order in Combined, corner in Separate), position and Move, the session rule, show seconds, opacity and auto-hide; the P.3 settings store takes these keys over.
- **Resource budget:** the window, and so its WebView, exists only while shown; hidden (by the hotkey, auto-hide or the switch) means destroyed, as with the dashboard. The 50 MB budget (§0) is for the app with the dashboard and the overlay closed. Shown, the overlay costs WebView2's processes (~78 MB in a release build with the dashboard closed and one panel; each further Separate panel ~17–20 MB, `docs/PERF.md`): **accepted** by the owner after 3.11, because the overlay is opt-in, hidden costs nothing and the cost is documented. While enabled and hidden with auto-hide `games`, a once-a-second check of the front app's kind decides when to show it; nothing else runs. A native layered Win32 window drawing the text itself (no WebView) stays a fallback idea for later.

## 10. Non-functional requirements

- **Performance:**
  - The sampler tick does at most ~1 ms of work. Exe info is cached per pid; audio session lists are cached for 2 s; no allocation-heavy work per tick.
  - Release build size target < 15 MB installer.
  - Verify with Task Manager over a 1 h session with a game running.
- **Robustness:**
  - Every panic is logged with its thread, place and message before the app ends (task R.0.5, `logging::log_panics`). The message is cut before any value it quotes, and a formatted message of unknown form is replaced by its length, since it may hold a title.
  - Planned (task 7.9): a panic in a source thread is caught, and that source restarts after 5 s with its signal treated as "unknown" (falls back to false). Today release builds abort on any panic.
  - DB write failures are retried with in-memory buffering of up to 10 min of segments.
- **Logging:** `tracing` at info level to `logs/tracker.log` in the app data dir, timestamps in local time with the UTC offset (`2026-12-09T01:03:39.435+02:00`). Size-based rotation: when the next write would push the file past 2 MB it becomes `tracker.1.log` (older files shift up), keeping at most 5 files; the oldest is deleted. A write is never split, so one oversized event may exceed the cap. Debug builds also log to stderr. If the log file cannot be opened, the app runs on without it.
  - **Never log window titles, URLs or rule patterns.** Allowed: ids, lengths, counts, states, exe names, error codes. (Phase 6 scrubs exe names of ignored or aliased apps, §6.)
  - A test scans every `tracing` call in the Rust sources and fails if one mentions a title or URL.
- **Autostart:** `tauri-plugin-autostart` (HKCU Run key), started with `--minimized` so the dashboard does not open. **Prod only:** dev never registers the plugin, its commands refuse, and Settings shows a note instead of the toggle. The HKCU Run key (value named after the product) is the only record: no setting is stored. **On by default for new installs** (task 4.14): the first start, when there is no database yet, turns it on; with a database (an upgrade, or a reinstall that kept the data) it is never changed. The dashboard window has `create: false` in the config; setup opens it unless the app started with `--minimized`, and a second launch with `--minimized` opens nothing. Commands: `autostart_get` (`{available, enabled}`), `autostart_set(on)`.
- **Security:**
  - Tauri capabilities are limited to the app's own commands, tray, autostart and notifications. No shell or fs plugins exposed to the UI.
  - CSP (`app.security.csp`, also used in dev): `default-src 'self'; connect-src 'self' ipc: http://ipc.localhost; style-src 'self' 'unsafe-inline'`. `ipc:` / `http://ipc.localhost` are Tauri's local IPC endpoints (WebView2 uses the latter); without them `invoke` falls back to the slower postMessage path. `connect-src 'self'` keeps Vite's HMR websocket working in dev. Tauri adds nonces/hashes for its own inline scripts. No remote origin is allowed.
- **Tests:**
  - `tracker-core` logic (merger, state machine, privacy, categories, stats SQL against an in-memory DB) has unit tests.
  - Platform modules get smoke tests behind `#[cfg(windows)]` and `#[ignore]` where they need a desktop session.
  - UI: Vitest for formatting and view-model helpers.

### 10.1 Flavours, releases and backups

- **Flavours** (§0): `tauri.conf.json` is prod. `tauri.dev.conf.json` overrides `identifier` (`com.activitytracker.app.dev`), `productName` and the window title ("Activity Tracker DEV"); `pnpm tauri dev` always passes it (`app/scripts/tauri.mjs` adds `--config` for `dev`). Rust reads the flavour from the identifier before building the app; a debug build with the prod identifier shows an error box and exits. The dev tray icon is the app icon recoloured orange at run time, and the tooltip starts with "DEV · ". The data collected during development so far, in `com.activitytracker.app`, becomes the prod DB; dev starts empty or from a copy.
- **Release (prod):** `pnpm tauri build` makes an NSIS installer (per-user install, desktop and Start-menu shortcuts). One version number in `tauri.conf.json`, `app/package.json`, the Cargo manifests and `browser-extension/manifest.json`, `0.<phase>.<n>` (phase 3 → `0.3.0`, cut in task 3.10; phase 4 → `0.4.0`, task 4.11, which also bundles `native-host.exe` and the prod extension; RELEASE.md has the extension steps); a git tag `v<version>`; a short entry per release in `CHANGELOG.md`. The steps are in `docs/RELEASE.md`.
- **Every release is shareable** (task 5.9, standing rule): clean install without admin rights or tools, upgrade from any older release with data and backup, nothing of the build PC or of dev inside, an intentional first run, the extension setup explained in the app. `pnpm tauri build` cuts build paths from the binaries and links the C runtime into `native-host.exe` (up to 0.4.1 it needed `VCRUNTIME140.dll`, missing on a fresh Windows); `pnpm release:check` verifies what a script can, the checklist in RELEASE.md the rest.
- **DB backup before upgrade:** on start, before migrating, the app compares its version and latest migration with the DB's (`settings` key `app.last_version`, the migrations table). If either differs (or the DB has no recorded version, as with data from before 3.9), it copies the DB with `VACUUM INTO` (a consistent copy) to `<data dir>\backups\tracker-<old version>-<UTC date>.db` and keeps the last 5 (an old one that can't be deleted is logged and tried again next time, task R.0.4). If the backup fails, the app stops with an error (log and message box) instead of migrating without one. The same goes for a database that can't be opened (task R.0.3, `startup.rs`): the box says whether it is damaged (and how to go back to a backup), from a newer version (no backup is made then) or otherwise not available, and the app exits without changing it. Migrations stay forward-only; going back means reinstalling the old version and restoring a backup by hand (`docs/RELEASE.md`).
- **Copy prod → dev:** `pnpm db:copy-prod` copies the prod DB into the dev data dir with SQLite's online backup (consistent while prod runs; prod is opened read-only). It refuses while the dev app runs (its single-instance mutex `<identifier>-sim` exists) and backs up the existing dev DB into the dev `backups\` first. A `devtools` binary, not shipped.
- **Licenses** (task R.0.8): the app is MIT (`LICENSE`). `app/THIRD-PARTY-NOTICES.txt` lists every crate in the two programs, every npm package and font in the UI, the Rust standard library, SQLite and the WebView2 loader, with their license texts. `pnpm licenses:update` generates it (cargo-about, which stops at a license not accepted in `about.toml`, and `pnpm licenses`); `pnpm licenses:check`, also part of `release:check`, fails when it does not match the lock files. The installer puts both files next to the app.
- **Distribution to others** (task P.4):
  - NSIS installer with the WebView2 bootstrapper embedded, and a portable ZIP. First run needs no setup: the DB is created in the user's app data.
  - No admin rights anywhere (HKCU only). Windows 10 1903+ / 11.
  - The uninstaller offers to delete the user's data too (unchecked by default).
  - Updates are a manual download; the backup before migration above applies.
  - A user README: what is collected, that nothing leaves the PC, how Raw Input is used (event header only, never key contents), and the SmartScreen "More info → Run anyway" step while builds are unsigned.
  - Before the first share, the release build is checked for antivirus false positives (e.g. VirusTotal on the installer and exe).
  - Browser extension: published to the Chrome Web Store later; until then the app works without it (the Browser block then has no site data).
