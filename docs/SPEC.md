# Hourprint: specification

What the app does, the source of truth. This file is the core; the rest is in `docs/spec/`, one file per part. How the code is built: `docs/ARCHITECTURE.md`. What comes next: `docs/TASKS.md`.

A section number (§) exists once, in the file of this table. Numbers never change, so a reference in the code stays valid. **Planned** means: decided, not built yet.

| File | Sections |
| --- | --- |
| `SPEC.md`: scope, process, sampling, segments, states, pause, quality | 0, 1–1.2, 2–2.3, 3–3.2, 4–4.5 (without 4.2.1), 10, 10.1 |
| [`spec/store.md`](spec/store.md): tables, settings keys, backups | 5, 5.4 |
| [`spec/stats.md`](spec/stats.md): days, definitions, live time | 5.2, 8, 9.9 |
| [`spec/signals.md`](spec/signals.md): sound, microphone, fullscreen, gamepad, background layers | 2.4, 3.3 |
| [`spec/browser.md`](spec/browser.md): video, URLs, extension, native host | 4.2.1, 5.1, 7–7.5 |
| [`spec/overlay.md`](spec/overlay.md) | 9.10 |
| [`spec/app.md`](spec/app.md): window, dashboard, timeline, settings, tray, autostart | 9–9.3, 9.7, 9.8, 9.11 |
| [`spec/privacy.md`](spec/privacy.md) | 6–6.7, 9.6 |
| [`spec/categories.md`](spec/categories.md): planned | 5.3, 7.6, 9.5 |
| [`spec/reports.md`](spec/reports.md) | 9.4 |

## 0. Decisions and scope

| Topic | Decision |
| --- | --- |
| Platform | Windows 10 1903+ / Windows 11 only. Platform code lives behind `cfg(windows)` modules; core logic is platform-neutral so it can be unit-tested anywhere. |
| Process model | **One process.** The Tauri app runs the trackers in background threads and lives in the tray. Closing the dashboard window **destroys** the WebView (it is recreated on open), so idle memory stays low. |
| Single instance | `tauri-plugin-single-instance`, one instance **per flavour**: a second launch focuses the existing dashboard; prod and dev may run at the same time. The plugin names its lock after the Tauri identifier, so separate identifiers are enough. |
| Flavours | **prod** (identifier `com.hourprint.app`: the installed app used daily) and **dev** (`com.hourprint.app.dev`: `pnpm tauri dev` with the `tauri.dev.conf.json` overlay). The flavour follows the identifier at run time. Each has its own data dir, DB, logs, single-instance lock, native host name, named pipe and extension ID (§7.1, §10.1). Dev shows "DEV" in the window title and tray tooltip and uses a different tray icon. A debug build with the prod identifier refuses to start, so development never writes to prod data. |
| Distribution | NSIS installer with desktop and Start-menu shortcuts, per-user, no admin rights, unsigned at first. Every release can be given to anyone (§10.1). No portable ZIP (owner, Dec 31). |
| Browsers | Chromium family only: Chrome, Edge, Brave, Vivaldi, Opera, Chromium. One MV3 extension. **No Firefox** (planned for after the MVP). The protocol (§7.3) and the native host are browser-neutral, so adding it needs no rework. |
| DB encryption | Planned for after the MVP (SQLCipher). Until then plain SQLite; the schema needs no changes to add it. |
| Charts | ECharts (tree-shaken via `echarts/core`). It covers heatmaps, the custom timeline and treemaps with one library. |
| Network | None. No telemetry, no update checks, no remote fonts. CSP blocks all remote origins. Updates are a manual download. (The installer's embedded WebView2 bootstrapper may download WebView2 at install time if it is missing; the app itself never connects.) |
| Resource budget | < 50 MB RAM (app process, dashboard and overlay closed; the overlay is opt-in and its cost while shown is in `docs/PERF.md`, §9.10); < 0.5 % average CPU of one core; DB writes batched to at most one transaction every 10 s in steady state. |

Planned for after the MVP: goals and limits, Pomodoro focus mode, history search, editor project tracking, Steam and Spotify integrations, CSV/JSON export, SQLCipher, Linux/macOS.

## 1. Architecture

```
 sampler thread (1 Hz) ───────┐  Heartbeat
 system-events thread ────────┤  SystemEvent (lock/unlock/suspend/resume/shutdown)
                              ▼
                     collector thread  (owns all tracking state)
                        ├─ time, presence   (late samples, gaps, clock changes; away, pause)
                        ├─ stages           (browser, video, background: what modules add;
                        │                    categories planned)
                        ├─ privacy gate     (BEFORE anything is stored; only cleared names
                        │                    get an id; rules planned)
                        ├─ idle judge       (active/passive/afk, retroactive)
                        ├─ tracks           (samples → segments; main and background layers)
                        ├─ journal          (batched SQLite transactions)
                        └─ live view        (what the UI sees before it is stored)
                              ▼
                     SQLite (WAL)  ◄── read-only connection(s) ── Tauri commands ── React UI / tray

 pipe-server thread ── last reported tabs (shared, fixed size) ──► browser and video stage
```

- The sampler and system-events threads talk to the collector over one `std::sync::mpsc` channel. What the browser extensions report goes past it: the stages read the latest state at each heartbeat. The collector is the only writer to `segments`. UI commands that write (settings; planned: rules) go through one separate write connection that stays open; SQLite WAL serializes them. A changed setting or app rule is stored first and then reaches the collector as a new `Config`, so it counts from the next sample on. Only the collector writes segments in steady state; no UI command edits them.
- The collector owns a `Clock` trait (`now_ms()` wall clock, `mono_ms()` monotonic ms), so tests drive it with a fake clock (`FakeClock`: `advance` moves both clocks, `jump_wall` moves only the wall clock).
- All Win32 access is isolated in `tracker-win`. The collector only sees plain structs.
- The engine names no module. The app passes it the stages in a fixed order; without any it records apps, window titles (not a browser's) and states.

### 1.1 Repository layout

The crates, folders and what may use what: `docs/ARCHITECTURE.md` §2 and §3.

`native-host` is a program of its own: the browser starts a fresh process for each connection, so it stays tiny, never touches the database and uses only the crate `tracker-browser`.

### 1.2 Modules (planned)

- **The core is always on:** window in front, input, active / AFK / away, pause, database and backups, settings, statistics, tray, dashboard, and the privacy gate before storage.
- **Modules can be switched off while the app runs:** Browser, Video, Sound, Microphone, Fullscreen, Gamepad, Background layers, Overlay, Privacy; once they exist also Categories and Reports. Table and design: `docs/ARCHITECTURE.md` §10.
- **Off means:** nothing of the module runs and it records nothing new. Its old data is kept and shown. (Categories and reports are hidden instead.)
- **Needs:** Video needs Browser, Background needs Sound. Without what it needs a module is off; the owner's own choice is kept and works again later.
- **Sound and Microphone** are separate. Sound off: no app sound and no tab sound counts as passive. Microphone off: a call doesn't.
- A switch works from that moment on and never rewrites earlier time.
- **Switching a module off never makes the app less private** (§6.7).

## 2. Data collection

Sound and microphone in detail: §2.4 (`spec/signals.md`).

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
| Process info | `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION)` + `QueryFullProcessImageNameW`; display name from the exe's `FileDescription` (version resource, read once per process on a cache miss, trimmed, ≤ 80 chars). It fills `apps.display_name` only while that is NULL, so a name set by hand is kept; an app without one shows its exe name. The app's own program (`hourprint.exe`) is always "Hourprint", also a dev build, whose description says DEV (P.4.10). | Cached by `(pid, process creation time)` so a reused pid is not misidentified. If access is denied (elevated process), use `exe_name` = `"<elevated>"` with an empty path, still tracked and not cached. The cache is LRU-bounded (64 processes). The `FileDescription` is read with the path on a cache miss (once per process), not per tick. |
| Keyboard/mouse input | Raw Input (`RegisterRawInputDevices`, `WM_INPUT`); fallback `GetLastInputInfo` | Only input from a physical device counts. See 2.2.1. |
| Gamepad | XInput (`XInputGetState`, packet number change = input; sticks with a deadzone, triggers > 30; a held button or drift inside the deadzone is not new input, letting go is) | Poll connected slots every tick; re-probe disconnected slots every 5 s, at most one per tick (probing an empty slot is slow). XInput works for background processes; Windows.Gaming.Input (gilrs default backend) may not. DirectInput-only pads: planned for after the MVP, via gilrs. |
| Audio | Core Audio: `IMMDeviceEnumerator` → default render endpoint → `IAudioSessionManager2` → sessions → `IAudioSessionControl2::GetProcessId` + `IAudioMeterInformation::GetPeakValue` | See 2.4. Re-enumerate sessions every 2 s; read peak meters every tick. |
| Microphone | Same, on the default **capture** endpoints (console and communications role): any session in `AudioSessionStateActive`, checked every 2 s | A call counts for the app that holds it (the recording process is of the family of the window in front), and for a game wherever it is held (§4.2). |
| Fullscreen | `MonitorFromWindow` + `GetMonitorInfoW`; window rect (`DwmGetWindowAttribute(DWMWA_EXTENDED_FRAME_BOUNDS)`) equals the monitor rect, ±2 px | Shell classes excluded. A maximized window with a caption or sizing border is not fullscreen: on a monitor without a taskbar it covers everything too. Not used for a browser tab the extension reports (§4.2.1). |
| Video | the extension's `video` message (§7.3): a content script sees the page's `<video>` elements | Browsers with the extension only. See 4.2.1. |
| Lock/unlock | `WTSRegisterSessionNotification` on a hidden top-level window (never shown): `WTS_SESSION_LOCK/UNLOCK`, `WTS_CONSOLE_DISCONNECT/CONNECT`, `WTS_REMOTE_DISCONNECT/CONNECT` | Runs on the system-events thread with its own message loop. Not a message-only window: those do not receive the `WM_POWERBROADCAST` and end-session broadcasts. |
| Sleep/resume | `WM_POWERBROADCAST`: `PBT_APMSUSPEND`, `PBT_APMRESUMEAUTOMATIC` (and `PBT_APMRESUMESUSPEND`, a no-op duplicate) | Same hidden window. |
| Shutdown/logoff | `WM_QUERYENDSESSION` (always allowed) / `WM_ENDSESSION` (wParam TRUE) | The window procedure sends `EndSession` and blocks until the collector has flushed the open segment (at most 4 s); Windows then ends the process. |

### 2.2.1 Physical keyboard/mouse input

`GetLastInputInfo` cannot be the idle source: it also counts synthetic input (`SendInput` and similar). Some games inject input to defeat their own AFK kick; Aion 2, for example, injects one mouse event every ~50 s, so an idle player never reached the AFK threshold. Raw Input tells the two apart: synthetic input arrives with a NULL device handle.

- **Source.** The system-events window (the hidden top-level window above) registers Raw Input for generic mouse (usage page 1, usage 2) and keyboard (1, 6) with `RIDEV_INPUTSINK`, so input arrives while other apps are focused. On `WM_INPUT` it reads only the `RAWINPUTHEADER` (`GetRawInputData(RID_HEADER)`); if `hDevice` is not NULL, it stores the current wall-clock time as the last physical input (an atomic shared with the sampler). The message is then passed to `DefWindowProcW`, as Raw Input requires. This applies to every app; there is no per-app exception.
- **Rest after input (P.7).** After input the window's thread sleeps for 500 ms and then handles what came meanwhile together, because waking up for every mouse message costs more than reading it. So the time of the last input can be up to 0.5 s late. Every other message (lock, sleep, shutdown) ends the rest at once.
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
- **Known limits** (accepted): input through remote desktop tools (TeamViewer, AnyDesk, Parsec) and the on-screen keyboard is usually injected, so it does not count unless "trust synthetic input" (`afk.trust_synthetic`, Settings → Tracking, default off) is on: then injected and unmatched input counts as keyboard and mouse input, everywhere. Touch and pen input is not registered.
- **Why there is no per-app exception list (task 7.11).** Raw Input says only that input has no device, not which program made it (the low-level hooks add an "injected" flag and no more). The window in front does not tell either: the on-screen keyboard never comes to the front, and a remote desktop tool types into whatever is in front. "The program is running" fails too, since remote desktop tools run as a service all day, so it would trust a game's made-up input whenever one is installed.

### 2.3 Gap and clock handling

- `gap = hb.mono_ms - prev.mono_ms - 1000`: the hole between the end of the previous sample and this one, the same measure as the §3.2 merge rule. If `gap > 3000`: close the open segment at its current end.
- If `gap > 60_000` and no system event was received during it: insert an `away` segment with `away_reason = 'unknown'` from the previous sample's end to this heartbeat (missed sleep, hung process). Pending time stays `active`, as when going away. If a system event was received, its boundaries (§4.3) already cover the gap. While already away, the current `away` segment is extended over the gap instead.
- **Monotonic clock and sleep.** The monotonic clock is Rust's `Instant`, which is `QueryPerformanceCounter` on Windows. Microsoft documents that QPC counts "the time when the machine was in a sleep state such as standby, hibernate, or connected standby" (*Acquiring high-resolution time stamps*), so across a sleep the wall and monotonic deltas agree. Rust itself leaves this unspecified, so the check below does not rely on it. On resume the collector logs `resumed from sleep` with the sleep length on each clock (`wall_ms`, `mono_ms`); equal values confirm the behavior on a given machine.
- If the wall-clock delta and the monotonic delta differ by > 5 s (time change or NTP jump), this check replaces the gap rules: close the open segment and start fresh, and drop the pending buffer (its times are on the old clock; it stays stored as `active`). The deltas are measured from the previous heartbeat and, if a system event arrived since, also from that event; the larger difference counts. So a jump right after an event (e.g. an NTP sync just after resume) is caught even if the monotonic clock had not counted the sleep before it. After a backward jump, the time up to the closed segment's end is already stored: heartbeats before it are dropped and no segment starts before it, so `main` segments never overlap. Never write a segment with `end_ms < start_ms`. One case is taken back (task F.1.7): if a jump forward is followed within an hour (monotonic) by a jump back of the same size (within 5 s), the clock was wrong in between, so the segments recorded since the forward jump, on every layer, move back by it, and recording goes on at once. The app remembers the forward jump only while it runs, and not when a system event had already stretched the earlier time into the new clock.
- Smaller backward corrections (≤ 5 s) and sampler jitter are absorbed, not treated as jumps: a sample never starts before the open segment's end (the merger and the pending buffer see the same shifted sample, so the retroactive rewrite still lines up), and after any segment is closed outside the merger (gap, jump) nothing starts before its end; a heartbeat before it is dropped. An `away/unknown` gap that lies wholly before that point is already stored and is not inserted. "Never overlap" means no two `main` segments share any time; an empty segment (`start_ms == end_ms`) holds none.
- On startup, gaps before the first heartbeat are not backfilled. The UI shows them as "No data" (hatched on the day strip, §9.2).
- On startup the end of the last stored `main` segment is read, and nothing new starts before it (task F.1.10): a restart while the clock is behind writes nothing over stored time.
- **Saying when nothing is recorded** (task F.1.5). The live snapshot carries a `trouble` while tracking is on but nothing is stored: `write_failed` (a heartbeat or a write failed and no clean write followed, e.g. a full disk; what waits in memory is written once there is room) or `clock_behind { until_ms }` (heartbeats are dropped because stored time ends more than 5 s ahead). The dashboard shows it above everything, the tray tooltip says it instead of today's time. For a clock behind, the dashboard offers **Record again now**, confirmed once: it backs the database up, removes the stored time after this moment on every layer, and records at once. A failed write only gets the message.

## 3. Segments: merging

Background layers: §3.3 (`spec/signals.md`).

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

## 4. Activity state machine

Video: §4.2.1 (`spec/browser.md`).

### 4.1 States

| State | Meaning |
| --- | --- |
| `active` | input within the threshold (provisional until confirmed, see 4.3) |
| `passive` | no input for ≥ threshold, but a passive signal allowed by the app's policy is present (audio, fullscreen, mic, or a video playing in the window in front, §4.2.1), and the last input is at most the passive cap ago |
| `afk` | no input for ≥ threshold and no allowed passive signal, or the passive cap is exceeded |
| `away` | locked, asleep, shut down, or console disconnected |

### 4.2 Thresholds and passive signals

Resolution order for the focused app: per-app setting → app kind default → global default.

| Kind | AFK threshold (default) | Signals that keep it passive (default) |
| --- | --- | --- |
| global / `app` | 180 s | sound, video, fullscreen, mic |
| `browser` | 300 s | sound, video, fullscreen, mic (tab audio when the extension is connected) |
| `game` | 60 s | mic, video |

- Allowed range is 30–1800 s, for the settings (`afk.default_s`, `afk.browser_s`, `afk.game_s`) and per-app values (`apps.afk_threshold_s`, `apps.passive_signals`; NULL inherits from the kind). The desktop (no app) uses the global threshold.
- "Back to defaults" in Apps and games clears every per-app value and kind set by hand, after asking (7.12.9).
- A change of a setting, or of an app's kind, threshold or signals, counts from the next sample on (§1). Stored states are not rewritten.
- Game rule: a focused game playing audio or running fullscreen with no input is **AFK**, not passive. Only an active call (mic) makes it `passive`, so "played" time is `active` only.
- App kind (`apps.kind`) is automatic unless the user set it (`kind_manual = 1`); nothing automatic ever overrides a manual kind.
  - `browser`: a built-in exe list (chrome, msedge, brave, vivaldi, opera, chromium).
  - `game`: a built-in exe list for games outside library folders (`aion2.exe`, Battle.net games such as `wow.exe`), or an exe whose path is inside a game library folder: `\steamapps\common\`, `\Epic Games\`, `\GOG Galaxy\Games\`, `\GOG Games\`, `\EA Games\`, `\Ubisoft Game Launcher\games\`, `\Riot Games\`, `\XboxGames\` (case-insensitive). The kind never comes from categories (decided in 7.0: the core does not depend on that module, and the seed rule "app kind = game → Games" goes the other way); to make an app a game by hand, use Passive → Apps and games (§9.7).
  - **Known non-game tools stay `app`** even inside a library folder: launchers (`\Epic Games\Launcher\`, `\Riot Games\Riot Client\`), tools installed through Steam (Wallpaper Engine, SteamVR, Soundpad, Lossless Scaling, Blender, fpsVR, OVR Advanced Settings, Steamworks Shared) and `\_CommonRedist\` installers, matched by folder or by exe name (`wallpaper64.exe`, `vrmonitor.exe`, `soundpad.exe`, …). The built-in game exe list wins over this.
  - `app`: everything else. `system` is only set by hand.
  - Detection runs when an app is first recorded, when its path changes, and on every database open. On open it upgrades automatic `app` kinds (so apps recorded before a rule existed pick it up) and turns automatic `game` kinds of known tools back into `app`. It never changes a manual kind. The lists live in `browsers.rs` (`BROWSERS`) and `model/app.rs` (`GAME_EXES`, `GAME_DIRS`, `NON_GAME_DIRS`, `NON_GAME_EXES`).
  - **Manual override:** `app_set_kind(id, kind)` stores the kind with `kind_manual = 1`; `kind: null` hands the app back to detection. The Settings UI is Passive → Apps and games (§9.7).
- **Each app's signals** can be chosen: any of sound, video, fullscreen and mic; none of them means it is never passive (7.12.4; before, `all | mic_only | none`).
- **Whose signal** (owner, Dec 27): sound is the front app's own; a video counts in the window it plays in (§4.2.1); a call counts for the app that holds it, and for a game wherever it is held.
- **Lists** (7.12.4): passive time and the background (§3.3) each have a block list and an allow list of apps and sites, and at most one list of a part works. With the block list what is in it does not count; with the allow list only what is in it counts. A list is turned on by the user; adding to it does not. Lists act on new time: past time is not changed. A background list can also **hide past time** (7.12.5, "Also hide past time", settings `counts.background.<list>.hide_past`): while that list works, the statistics leave out the background rows it keeps out; nothing is deleted, "Seen lately" still shows them, and used time is never affected.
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
- **Retroactive rewrite.** On the crossing tick the writer runs one transaction: trim or split every `main` segment overlapping `(input_ms, now]`, then insert the reclassified runs. Pending samples are written immediately as `active` so the live UI is correct in the common case. Only the time the pending runs cover is rewritten: gaps between runs and time before the oldest kept run (buffer full, or the tracker started while already idle) stay as stored. Input confirms the time before `input_ms`; a run that contains `input_ms` keeps only its part after it. If the rewrite fails, its segments are kept and stored by the next flush that succeeds, whatever happened in between (input, away, pause).
- Under-threshold reading or watching counts as `active` if input resumes before `T`.
- **Overlapping away causes.** Lock, sleep and disconnect are tracked as separate flags, each cleared only by its own leave event: unlock clears lock and disconnect, resume clears sleep, connect clears disconnect. End session is final. The user is away while any flag is set; the reason is the strongest one set: `shutdown > sleep > disconnect > lock`. So lock → sleep → resume → unlock gives `away/lock`, `away/sleep`, `away/lock` segments, and resuming onto the lock screen stays away until the unlock.
- **Away boundaries** are the event times: going away cuts the open segment at the event and opens an `away` segment there; heartbeats while away (the sampler keeps running) extend it; a reason change switches segments at the event; leaving away ends the `away` segment at the event, even across a sleep with no heartbeats (`[suspend, resume]`). Leaving away counts as input at the event time (`input_ms := max(input_ms, event)` from then on).
- Events and heartbeats share the collector's channel. A heartbeat whose monotonic time is before the latest event's was sampled before it and is dropped.
- Away segments get `app_id = NULL`. A lock while idle does **not** reclassify pending time as AFK. Pending is resolved as `active` at the lock moment if `idle < T`.
- Only physical keyboard/mouse input (and gamepad) counts as input: injected or synthetic input is filtered out (§2.2.1). Its known limits (remote desktop tools and the on-screen keyboard do not count; touch and pen are not registered; synthetic input counts while an elevated window is in front of a non-elevated tracker) are in §2.2.1; an opt-in exception list is planned.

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
16. No input, video playing (no audio, not fullscreen) in the window in front → passive; in another window → AFK.
17. Video paused, no input, fullscreen browser tab → AFK.
18. Passive longer than the cap since the last input → AFK from the cap on; new input → active.

### 4.5 Pause

15 min, 30 min, 1 h or until resumed, from the tray and the sidebar (a command takes 1–1440 minutes). Stored in `tracking.paused_until_ms` (the end as UTC epoch ms, or JSON `null` for until resumed; no row = not paused), so it survives a restart; a stored pause that ran out is dropped on start.

- No samples at all: the sampler skips its tick. The open segment ends at the pause and is written at once; pending time stays `active`, as when going away. Paused time has no segments and shows as "No data" (never `away/unknown`: pause and resume count as system events for the §2.3 gap rule).
- The `tracking` event reports every change, also a pause that runs out.
- A timed pause ends by itself on the first tick at or after its end. Resuming counts as input, like leaving away; if the session was locked meanwhile, an `away` segment starts at the resume instead. Lock and unlock while paused store nothing.
- The UI shows "Paused · 12 min left" or "Paused until resumed"; the tray icon turns grey with a pause badge and its tooltip names the pause.

## 10. Non-functional requirements

- **Performance:**
  - The sampler tick does at most ~1 ms of work. Exe info is cached per pid; audio session lists are cached for 2 s; no allocation-heavy work per tick.
  - Release build size target < 15 MB installer.
  - Verify with Task Manager over a 1 h session with a game running.
- **Robustness:**
  - Every panic is logged with its thread, place and message before the app ends (`logging::log_panics`). The message is cut before any value it quotes, and a formatted message of unknown form is replaced by its length, since it may hold a title.
  - Release builds abort on any panic, so the app then starts itself again, in the tray (task 7.9; owner, Dec 26, instead of restarting one source: it covers every thread and leaves nothing half working). Only after a start that worked, and at most 3 times in 10 minutes. The new process waits for the old one to be gone; what was not yet written (normally under 10 s) is lost.
  - A failed DB write is kept in memory and tried again at the next flush (§3.2). While it keeps failing, closed segments older than 10 min are given up (their count is logged).
- **Logging:** `tracing` at info level to `logs/tracker.log` in the app data dir, timestamps in local time with the UTC offset (`2026-12-09T01:03:39.435+02:00`). Size-based rotation: when the next write would push the file past 2 MB it becomes `tracker.1.log` (older files shift up), keeping at most 5 files; the oldest is deleted. A write is never split, so one oversized event may exceed the cap. Debug builds also log to stderr. If the log file cannot be opened, the app runs on without it.
  - **Never log window titles, URLs or rule patterns.** Allowed: ids, lengths, counts, states, exe names, error codes. (Planned: exe names of ignored or aliased apps are left out, §6.)
  - A test scans every `tracing` call in all crates and fails if one mentions a title or URL.
- **Autostart:** §9.11.
- **Security:**
  - Each window may call only the commands it uses (`app/src-tauri/capabilities/`): the dashboard all but the overlay's own, an overlay window only `overlay_move_end`. Of Tauri's own commands both may listen to events, and an overlay window may start dragging. No shell or fs plugins exposed to the UI.
  - CSP (`app.security.csp`, also used in dev): `default-src 'self'; connect-src 'self' ipc: http://ipc.localhost; style-src 'self' 'unsafe-inline'`. `ipc:` / `http://ipc.localhost` are Tauri's local IPC endpoints (WebView2 uses the latter); without them `invoke` falls back to the slower postMessage path. `connect-src 'self'` keeps Vite's HMR websocket working in dev. Tauri adds nonces/hashes for its own inline scripts. No remote origin is allowed.
- **Tests:**
  - the logic in `crates/` (merger, state machine, stats SQL; later privacy and categories against an in-memory DB) has unit tests.
  - Platform modules get smoke tests behind `#[cfg(windows)]` and `#[ignore]` where they need a desktop session.
  - UI: Vitest for formatting and view-model helpers.

### 10.1 Flavours, releases and licenses

- **Flavours** (§0): `tauri.conf.json` is prod. `tauri.dev.conf.json` overrides `identifier` (`com.hourprint.app.dev`), `productName` and the window title ("Hourprint DEV"); `pnpm tauri dev` always passes it (`app/scripts/tauri.mjs` adds `--config` for `dev`). Rust reads the flavour from the identifier before building the app; a debug build with the prod identifier shows an error box and exits. The dev tray icon is the app icon recoloured orange at run time, and the tooltip starts with "DEV · ". Dev starts empty or from a copy of prod (§5.4).
- **Every release is shareable** (standing rule): clean install without admin rights or tools, upgrade from any older release with data and backup, nothing of the build PC or of dev inside, an intentional first run, the extension setup explained in the app. Versions, steps and checklist: `docs/RELEASE.md`.
- **Backups** before an upgrade and the copy of prod for dev: §5.4.
- **Licenses**: the app is MIT (`LICENSE`). `app/THIRD-PARTY-NOTICES.txt` lists every crate in the two programs, every npm package and font in the UI, the Rust standard library, SQLite and the WebView2 loader, with their license texts. `pnpm licenses:update` generates it (cargo-about, which stops at a license not accepted in `about.toml`, and `pnpm licenses`); `pnpm licenses:check`, also part of `release:check`, fails when it does not match the lock files. The installer puts both files next to the app.
- **Name** (P.4.3, owner, Dec 31): the app is called **Hourprint** everywhere: `APP_NAME`, `productName`, the identifier `com.hourprint.app`, `hourprint.exe`, the pipe and the native host. Up to 0.7.0 it was Activity Tracker (`com.activitytracker.app`, `activity-tracker.exe`). Only the repository keeps the old name. The upgrade:
  - To Windows it is another program, so the setup first runs the old one's uninstaller silently (it keeps the data) and takes over "Start with Windows" (`nsis/hooks.nsh`); if that fails, nothing is installed.
  - The first start moves the database, the salt, backups and logs from the old data folder into the new one, file by file (`old_folder.rs`): the database first under another name, its real name last, so a move cut short goes on at the next start. A database already in the new folder is never replaced. If the old app runs or a file can't be moved, the app says so and does not start with an empty database. What the app makes anew (the native host, the WebView's folder) is deleted, so the little that the WebView remembers (e.g. the last way a chart was colored) starts afresh.
  - Registering the native host removes the registry keys of the old name.
  - Migrations 012 and 013: the app's own time stays one app, under the new name, and rules for it still match.
  - Going back to 0.7.0: a backup from `backups\` copied by hand into the old folder.
- **Icon**: the day as a ring in the colors of Active, Passive and AFK. `pnpm icons` makes all files from two drawings in `src-tauri/icons/`.
- **Sharing with others** (P.4):
  - The WebView2 bootstrapper is embedded in the installer; it downloads WebView2 from Microsoft only on a PC without it. First run needs no setup: the DB is created in the user's app data. No portable ZIP (owner, Dec 31): autostart and the native host need a fixed place, and the data is not in the folder anyway.
  - No admin rights anywhere (HKCU only). Windows 10 1903+ / 11.
  - **Uninstalling** always removes the Run value and the native host's registry keys, and ends the copies of the host that browsers run (`nsis/hooks.nsh`). "Delete the application data" (unchecked by default) also deletes the data folder.
  - Updates are a manual download; the backup before migration (§5.4) applies.
  - For users: `README.md`, `README.uk.md` and `PRIVACY.md`. First given to people the owner knows; GitHub releases and a website of its own later (`docs/IDEAS.md`).
  - Before the first share, the installer and the programs are checked for antivirus false positives: Microsoft Defender, then VirusTotal, only with the finished installer (allowed by the owner, Dec 31).
  - Browser extension: goes to the Chrome Web Store after phase 8 (`docs/STORE.md`; owner, Dec 31: every update waits for a review there); until then, and in any case beside it, it is loaded from the app's folder. The app works without it.
