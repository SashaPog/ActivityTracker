# Architecture (as built)

How the code works today, at version 0.5.0 (commit `f0a6329`). It describes; it does not judge or propose. Problems are in [`AUDIT.md`](AUDIT.md), intended behavior in [`SPEC.md`](SPEC.md).

## 1. Overview

One Windows process (`activity-tracker.exe`) samples what is in front once a second, turns the samples into time segments, stores them in SQLite, and shows them in a WebView dashboard, a tray tooltip and an overlay. Browsers start a second, tiny process (`native-host.exe`) that relays messages from the extension.

```mermaid
flowchart LR
  subgraph Browser
    V[video.js<br/>content script] --> BG[background.js<br/>service worker]
    P[popup.js] <--> BG
  end
  BG <-- "Native Messaging (stdio)" --> NH[native-host.exe]
  NH <-- "named pipe, per user" --> PS

  subgraph App["activity-tracker.exe"]
    subgraph Sources
      S[tracker-sampler<br/>1 Hz]
      E[tracker-system-events<br/>hidden window, Raw Input]
      PS[browser-pipe<br/>+ browser-conn per host]
    end
    E -. "PhysicalInput (atomics)" .-> S
    S -- Heartbeat --> Q[(one mpsc channel)]
    E -- Event, Flush --> Q
    PS -- Browser --> Q
    Q --> C[tracker-collector<br/>Collector]
    C -- "segments, pause" --> DB[(SQLite WAL)]
    DB -- "one read-only connection<br/>(reader mutex)" --> L[live-ui<br/>1 s emitter]
    DB --> M[main thread<br/>Tauri loop, commands, tray]
    M -- "settings: new connection per write" --> DB
    C -. "Snapshot reply" .-> L
    C -. "Snapshot reply" .-> M
    PS <--> H[BrowserHub]
    M <--> H
  end
  L -- "events: live, overlay" --> W[WebView: dashboard, overlay]
  W -- "invoke (29 commands)" --> M
```

## 2. Crates and packages

| Unit | Role | Depends on |
|---|---|---|
| `tracker-core` | Library: model, collector, db, stats, overlay logic, browser protocol and pipe, Win32 code | `windows`, `rusqlite`, `serde`, `chrono`, `tracing`, `thiserror` |
| `native-host` | stdio ⇄ pipe relay | `tracker-core` (protocol, pipe) |
| `app/src-tauri` | Tauri shell: commands, tray, windows, live emitter, browser registration | `tracker-core`, Tauri 2 and 3 plugins (single instance, autostart, global shortcut) |
| `app/src` | React UI, two entries: `index.html` (dashboard, settings) and `overlay.html` | Tauri API, ECharts |
| `browser-extension` | MV3 extension, plain JS | Nothing; has its own copy of `tokens.css` |
| `devtools` | `copy-prod-db`, not shipped | `tracker-core` |

Lines, including tests: `tracker-core` 22,705; `app/src` 10,241; `app/src-tauri` 4,188; extension 1,312; `devtools` 359; `native-host` 314. Rust is 15,935 lines of code and 11,714 of tests.

## 3. Modules of `tracker-core`

| Module | Responsibility |
|---|---|
| `model` | `Heartbeat`, `SampleKey`, `Segment`, states, layers, ids; also `Clock` and its implementations, and the built-in browser, music and game lists |
| `collector` | `mod.rs`: the `Collector`. Parts: `merger` (equal samples → one segment), `state` (active/idle), `pending` (time since the last input), `away`, `browser` (which tab a window shows), `background` (watch and audio layers), `live` (snapshot, sessions). Its tests: `collector/tests.rs`, and 1,000 recorded days in `collector/tests/recorded.rs` ([`QUALITY.md`](QUALITY.md#recorded-days)) |
| `runtime` | Starts the sampler (`runtime/sampler.rs`) and collector threads, owns the channel, pause and stop |
| `browser` | `protocol`, `hub` (connections), `pipe_server`, `registration` (manifest and HKCU keys), `url`, `psl` |
| `db` | `schema` (2 migrations), `repo` (writes), `settings`, `backup` |
| `stats` | `range` (days, weeks), `summary`, `blocks`, `top`, `detail`, `strip`, `today`, `live` (unstored time on top of stored). Tested on a generated year: `stats/tests/large_history.rs` |
| `overlay` | `settings`, `view` (widget contents), `place` (positions) |
| `platform` | Pure helpers (`audio`, `gamepad`, `input`, `cover`, `process_cache`) and `windows/` with all Win32 code (13 files with `unsafe`) |
| `pause`, `flavour`, `logging`, `error` | Pause switch, prod/dev names, rotated log, error type |

`privacy/` and `categories/` do not exist yet. Their tables and `segments` columns do, since migration 001.

### Who depends on whom

```mermaid
flowchart TD
  runtime --> collector
  runtime --> browser
  runtime --> db
  runtime <--> platform
  collector --> browser
  collector --> db
  collector --> platform
  browser --> platform
  stats --> collector
  stats --> browser
  stats --> db
  overlay --> stats
  overlay --> collector
  overlay --> db
  db --> pause
```

Every module also uses `model`. Two edges are unexpected:

- **`runtime` ⇄ `platform::windows` is a cycle.** The runtime creates the Win32 sources; `events.rs` uses `EventSink` and `sampler.rs` uses `HeartbeatSource`, both defined in `runtime`.
- **`stats` and `overlay` use `collector`** for the `LiveSnapshot` types.

Seams that are traits: `HeartbeatSource` (`runtime.rs:42`), `SegmentStore` (`collector/mod.rs:88`), `Clock` (`model.rs`), `Outbox` (`browser/hub.rs`), `PadProbe` (`platform/gamepad.rs`) and `ProcessProbe` (`platform/process_cache.rs`). Everything else is a direct call to a concrete type.

## 4. Threads

| Thread | Started in | Does | Ends |
|---|---|---|---|
| main | `app/src-tauri/src/lib.rs:122` | Tauri event loop, tray, window calls, and **all commands** (they are sync) | Exit |
| `tracker-sampler` | `Runtime::start` | Once a second builds a `Heartbeat` from all Win32 sources; ends timed pauses | Stop channel |
| `tracker-collector` | `Runtime::start_collector` | Owns the `Collector` and its write connection; the only writer of `segments` | When every sender is dropped |
| `tracker-system-events` | `platform/windows/events.rs` | Hidden window: lock, sleep, shutdown, clock change, Raw Input | Close message |
| `browser-pipe` | `browser/pipe_server.rs:47` | Accepts pipe connections | Lives as long as the process |
| `browser-conn` (one per host) | `browser/pipe_server.rs:88` | Reads messages, updates the hub, forwards to the collector, answers | Disconnect |
| `live-ui` | `app/src-tauri/src/live.rs:329` | Once a second, if a window or the overlay needs it: snapshot, queries, emits `live` and `overlay` | Lives as long as the process |
| `browser-status`, `tray-tooltip` | `browser.rs`, `tray.rs` in `app/src-tauri` | Short-lived jobs | When done |

`native-host` has two threads, one per direction.

## 5. Channels and shared state

- **Collector channel:** one unbounded `mpsc<CollectorMsg>`: `Heartbeat`, `Event`, `Flush(ack)`, `PassiveCap`, `Browser`, `Snapshot(reply)`, `Pause`, `Resume`. Handling them on one thread is what keeps the collector free of locks.
- **Sampler stop channel** and the **emitter's wake channel**, which overlay changes use.
- **`Tracker`** (`lib.rs:24`): `runtime: Mutex<Option<Runtime>>`, `reader: Mutex<Connection>` (the only read connection) and `db_path`.
- **Other shared state:** `Overlay` (two mutexes), `BrowserHub` (one mutex), `PauseSwitch` and `PhysicalInput` (atomics), `LiveDetail` (a flag for per-page live time).

## 6. Data flow

### From a sample to a segment

1. The sampler reads the foreground window, process, last physical input, audio, microphone, fullscreen and gamepad into one `Heartbeat`.
2. `Collector::process_heartbeat` drops stale samples, handles gaps and clock jumps, then `away`.
3. `sample_key` resolves app, title and site ids. For a browser window, `BrowserTabs::attribute` decides which reported tab it shows.
4. The state machine compares idle time with the app's threshold. Until it is crossed, samples count as active and are also kept as *pending*.
5. On crossing, the pending time is rewritten as `passive` or `afk` in one transaction. The signals are sound, fullscreen, microphone and a playing video, filtered by the app's policy and the passive cap.
6. The merger extends the open segment or closes it. Background layers are recorded separately.
7. Every 10 s the batch is written in one transaction. The idle rules are re-read at the same moment.

### From the database to the screen

- **Stored time:** React calls a `stats_*` command; Rust queries with the shared reader and returns a DTO.
- **Live time:** time since the last settled write comes from a `LiveSnapshot`. Queries stop at the settled point (`untilMs`) and the live part is added on top: in TypeScript for the dashboard (`dashboard/live.ts`), in Rust for the tray, popup and overlay.
- **Refresh:** the `live` event arrives every second. Stored stats are re-queried when the settled point moves, about every 10 s.

### Browser messages

Extension → `native-host` → pipe → `browser-conn`. The hub keeps connection status and answers (`hello_ack`, `status`); the same message goes to the collector as a `BrowserEvent`. The protocol is length-prefixed JSON, at most 1 MiB per frame.

### Settings

They are rows in `settings(key, value)` with a hand-written getter and setter per key. They reach the running tracker in three ways:

| Setting | How it is applied |
|---|---|
| Passive cap | `PassiveCap` message |
| AFK thresholds, app kind, policy | Re-read by the collector every 10 s |
| URL query allowlist | Read once at start |

The overlay and stats read their own settings from the database when needed. The strip's "Active hours" choice is in the WebView's `localStorage`.

## 7. Start and stop

**Start** (`lib.rs:122`): single-instance check → data folder → log → backup if the version changed → migrate and start the tracker → store the version → autostart for a new install → browser registration and pipe → overlay → emitter → tray → dashboard, unless started minimized.

**Stop:** `RunEvent::Exit` takes the runtime out of its mutex and stops it: events window, sampler, then a final flush by the collector.

## 8. UI

- **`App.tsx`** holds the screen, range and level. It renders the dashboard or Settings by a condition; there is no router.
- **`Dashboard.tsx`** uses `useDashboardStats` (five queries in parallel, plus the live part) and lays out a fixed set of cards.
- **`SettingsScreen`** has four hand-written sections: General, Tracking, Overlay, Data.
- **`Nav.tsx`** has a fixed item list; Timeline, Reports, Categories and Privacy are disabled.
- **`overlay/`** is a separate, small bundle that only listens to `overlay` events.
- **`api/`** holds one typed wrapper per command. Its types (`generated.ts`) are generated from the Rust DTOs.

## 9. What is fixed at build time

Features are wired by direct calls, not registered anywhere. These are the places that name them:

| What | Where |
|---|---|
| Signal sources | Fields of `Win32HeartbeatSource` (`platform/windows/sampler.rs`) and of `Heartbeat` (`model.rs`) |
| Services | Setup in `lib.rs:122` |
| Commands | `generate_handler!` (`lib.rs:189`) |
| Kinds, states, layers | Enums in `model.rs` and `CHECK` constraints in migration 001 |
| Overlay widgets | `WidgetId` and a `match` in each overlay module, in Rust and TypeScript |
| Dashboard cards, settings sections, navigation | JSX |
