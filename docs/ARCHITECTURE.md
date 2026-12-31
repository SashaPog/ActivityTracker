# Architecture (as built)

How the code works today, after the refactor (R.19.3). Intended behavior is in [`SPEC.md`](SPEC.md) and [`spec/`](spec/), the findings that led to the refactor in [`AUDIT.md`](AUDIT.md), and why it is built this way in [`decisions/`](decisions/).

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
    PS -- "latest state (SharedTabs)" --> C
    Q --> C[tracker-collector<br/>Collector]
    C -- "segments, pause" --> DB[(SQLite WAL)]
    DB -- "live reader" --> L[live-ui<br/>1 s emitter]
    DB -- "stats reader,<br/>live reader" --> M[blocking threads<br/>commands]
    M -- "settings: one write connection" --> DB
    C -. "Snapshot reply" .-> L
    C -. "Snapshot reply" .-> M
    PS <--> H[BrowserHub]
    M <--> H
  end
  L -- "events: live, overlay" --> W[WebView: dashboard, overlay]
  W -- "invoke (71 commands)" --> M
```

## 2. Crates and packages

| Unit | Role | Depends on |
|---|---|---|
| `crates/tracker-base` | What all share: model, clock, traits, the module table and what is in effect (`modules`), rules for sites and browsers, errors, log file | `thiserror`, `tracing` |
| `crates/tracker-store` | SQLite: schema, migrations, reads and writes of rows, settings, backup | `tracker-base`, `rusqlite`, `jiff`, `serde` |
| `crates/tracker-stats` | Queries over the stored segments, live time on top | `tracker-base`, `tracker-store` |
| `crates/tracker-categories` | Categories and productivity: rules, which one wins, their results per activity, changes with preview and undo, time by category | `tracker-base`, `tracker-store`, `tracker-stats`, `rusqlite` |
| `crates/tracker-signals` | The logic behind sound, gamepad, input and covered windows, and the background stage; no Win32 | `tracker-base` |
| `crates/tracker-win` | All Win32 code; the only crate with `unsafe` (the others forbid it) | `tracker-base`, `tracker-signals`, `windows` |
| `crates/tracker-browser` | Browser integration: protocol, connections, tabs, the browser and video stages, pipe server, registration | `tracker-base`, `tracker-win` (pipe, registry) |
| `crates/tracker-overlay` | Overlay: widgets, their content and places, hotkey | `tracker-base`, `tracker-store`, `tracker-stats` |
| `crates/tracker-engine` | Collector and its threads | `tracker-base`, `tracker-store`; only its tests use `tracker-browser`, `tracker-signals` and `tracker-stats` |
| `native-host` | stdio ⇄ pipe relay | `tracker-browser` only; no SQLite |
| `app/src-tauri` | Tauri shell: commands, tray, windows, live emitter, browser registration, the PIN lock (`lock.rs`), quick add and private mode (`quick.rs`) | The crates above, Tauri 2 and 3 plugins (single instance, autostart, global shortcut) |
| `app/src` | React UI, three entries: `index.html` (dashboard, settings), `overlay.html` and `widget.html` (the tray widget) | Tauri API, ECharts |
| `browser-extension` | MV3 extension, plain JS | Nothing; has its own copy of `tokens.css` |
| `devtools` | `copy-prod-db`, `pnpm db:measure`, `pnpm perf`; not shipped | The crates above |

The walls between the crates are their manifests, so the compiler rules out cycles. Only the shell knows all of them: the engine names no module and knows neither Win32 nor statistics. `tracker-signals` holds several small signals in one crate; the walls inside it are only visibility. A new dependency between our crates needs the owner's OK.

## 3. Rust modules

`model`, `browsers`, `web`, `draft`, `live`, `source`, `stage`, `pause`, `flavour`, `logging` and `error` are in `tracker-base`; `db` is `tracker-store`, `stats` is `tracker-stats`, `browser` is `tracker-browser`, `signals` and `win` are the crates of that name, `overlay` is `tracker-overlay`; `collector` and `runtime` are in `tracker-engine`. Helpers for tests of several crates (fixed random numbers, `HANG`) are in `tracker-base` behind the feature `test-support`.

| Module | Responsibility |
|---|---|
| `model` | `Heartbeat`, `SampleKey`, `Segment`, states, layers, ids, app kinds with the built-in music and game lists, `Clock`: one file per topic |
| `browsers` | The one list of browsers: exe, names, registry key, own pages. Adding a browser means editing it |
| `web` | Rules for sites, URLs and titles: `url`, `psl`, `title` |
| `live` | Types of the live snapshot: the collector makes it, statistics, overlay and shell read it |
| `draft` | One sample before the privacy gate: names in clear and passive signals |
| `privacy` | Privacy rules: matching, precedence, the stored form of a pattern. The gate, the store and the popup share it |
| `source`, `stage` | The traits between operating system and engine (`HeartbeatSource`, `SystemEventSink`), and between engine and modules (`Stage`) |
| `collector` | Heartbeats → stored segments. `Collector` only orders the calls of its parts, see [below](#the-collector). Its tests: `collector/tests.rs`, and 1,000 recorded days in `collector/tests/recorded.rs` ([`QUALITY.md`](QUALITY.md#recorded-days)) |
| `runtime` | Starts the sampler (`runtime/sampler.rs`) and collector threads, owns the channel and the loop that handles its messages (`runtime/collector_loop.rs`), pause and stop. Knows no Win32: the shell (`sources.rs`) creates the sources and attaches them |
| `browser` | `protocol`, `hub` (connections), `tabs` (which tab a window shows), `stage` (the browser and video stages, and `SharedTabs`, the state they read), `pipe_server`, `registration` (manifest and HKCU keys) |
| `db` | `schema` (4 migrations), `salt` (`salt.bin` and the alias hashes), `repo/` (writes, one file per table), `segment_store` (the trait the collector writes through, and its SQLite side), `cover` (the SQL function `revealed()`: may Hidden names be read), `settings`, `pin` (the Argon2id hash and the lockout), `backup` |
| `stats` | `counted`: the one definition of what counts (which rows, whether it is used time, which block, whose time), in SQL for stored and in Rust for live time, compared by a test. On it: `range` (days, weeks), `summary`, `blocks`, `top`, `detail`, `strip`, `live` (unstored time per day, and what is in front), `today` (stored + live for the tray, popup and overlay), `cover` (Hidden names out of the live snapshot, as `counted` does for stored time). Tested on a generated year: `tests/large_history.rs` |
| `overlay` | `settings` (with `widgets` and `legacy`), `view` (widget contents; `view/stored.rs` keeps stored totals between ticks), `place` (positions) |
| `signals` | Pure logic: `audio`, `gamepad`, `input`, `idle`, `cover`, and `background`, the stage that chooses what the background layers record |
| `win` | All Win32 code: the sources the sampler reads, `events`, `pipe`, `registry`, `process` with its `process_cache`, message box |
| `pause`, `flavour`, `logging`, `error` | Pause switch, prod/dev names, rotated log, shared error type. Everything that uses the database returns `tracker_store::StoreError`, which takes the shared one in |

`categories` is `tracker-categories` (tables of migration 005). It reads the stored activities and never takes part in recording: it resolves what is new when something reads categories. `segments.category_id` stays unused.

### The collector

One file per part in `collector/`, each with one job and its own tests. Only the journal and the dictionary write to the database, through `SegmentStore`.

| Part | Its one job |
|---|---|
| `config` | The settings it goes by; a change is a new one |
| `time_guard` | Late samples, gaps, clock changes: is this heartbeat usable? |
| `presence` (with `away`) | Away and paused; coming back counts as input |
| The stages | What the modules add to the `Draft`. Not part of the engine |
| `gate` | The privacy gate: draft → `Cleared` names by the `Policy` of the config (rules, salt, private mode, incognito). Nothing else can make one. No state, so it is a function |
| `record` | What one sample adds to the tracks: the window in front, or nothing, and what plays beside it |
| `privacy` | "Apply to past data" and "Reset PIN": the collector changes stored time, so nothing it holds brings a name back |
| `dictionary` | Cleared names → ids, with the last ones of each layer cached |
| `idle_judge` (with `state`, `pending`) | Active, passive or AFK; keeps the pending time and the rewrite until it is stored |
| `main_track`, `side_tracks` (with `merger`) | The open segments of `main` and of the background layers |
| `journal` | Batches, transactions, up to when time is stored and settled |
| `live` | Focus, sessions, the snapshot for the UI |

### Who depends on whom

```mermaid
flowchart TD
  runtime --> collector
  runtime --> db
  collector --> db
  browser --> win
  win --> signals
  stats --> db
  overlay --> stats
  overlay --> db
```

There are no cycles. Every module may also use the shared ones: `model`, `browsers`, `web`, `draft`, `live`, `source`, `stage`, `pause`, `flavour`, `logging`, `error`. The engine knows no module: the shell (`sources.rs`) passes it the stages in their order (browser, video, background).

Seams that are traits: `HeartbeatSource` and `SystemEventSink` (`source.rs`), `Stage` (`stage.rs`), `SegmentStore` (`segment_store.rs`), `Clock` (`model/clock.rs`), `Outbox` (`tracker-browser`, `hub.rs`), `PadProbe` (`tracker-signals`, `gamepad.rs`) and `ProcessProbe` (`tracker-win`, `process_cache.rs`). Everything else is a direct call to a concrete type.

## 4. Threads

| Thread | Started in | Does | Ends |
|---|---|---|---|
| main | `app/src-tauri/src/lib.rs` | Tauri event loop, tray, window calls. No database work once the app runs | Exit |
| Tauri's blocking threads | `commands::blocking` | The commands that use the database, the registry or files. A command that only reads memory runs on one of Tauri's async threads | When done |
| `tracker-sampler` | `Runtime::start` | Once a second builds a `Heartbeat` from the window, the input and the sources of the modules in effect; ends timed pauses | Stop channel |
| `tracker-collector` | `Runtime::start_collector` | Owns the `Collector` and its write connection; the only writer of `segments` | When every sender is dropped |
| `tracker-system-events` | `tracker-win`, `events.rs` | Hidden window: lock, sleep, shutdown, clock change, Raw Input | Close message |
| `browser-pipe` | `tracker-browser`, `pipe_server.rs` | Accepts pipe connections | The browser module is switched off, or exit |
| `browser-conn` (one per host) | `tracker-browser`, `pipe_server.rs` | Reads messages, updates the hub and `SharedTabs`, answers | Disconnect |
| `live-ui` | `app/src-tauri/src/live.rs` | Once a second, if a window or the overlay needs it: snapshot, queries, emits `live` and `overlay` | Lives as long as the process |
| `browser-status`, `tray-tooltip` | `browser.rs`, `tray.rs` in `app/src-tauri` | Short-lived jobs | When done |

`native-host` has two threads, one per direction.

## 5. Channels and shared state

- **Collector channel:** one unbounded `mpsc<CollectorMsg>`: `Heartbeat`, `Event`, `Flush(ack)`, `Configure`, `Snapshot(reply)`, `Pause`, `Resume`. Handling them on one thread is what keeps the collector free of locks.
- **Sampler stop channel** and the **emitter's wake channel**, which overlay changes use.
- **`Tracker`** (`tracker.rs` of the shell), each part behind its own mutex:
  - `runtime`: never held while waiting. `snapshot()` takes a sender from it and waits without the lock, so a pause never waits for a snapshot.
  - `stats_reader`: the statistics of the dashboard, which may take long.
  - `live_reader`: what has to answer at once (emitter, `live_now`, tray, popup, settings).
  - `writer`: whoever holds it is the only one that changes settings, from reading them to putting them in use. Never taken on the main thread, because a holder may wait for that thread (hotkey, window positions).
- **Order of changes:** the UI sends a change only after the one before has answered (`change` in `api/error.ts`). What the tray and the UI show of a pause is set on the main thread only (`tracking::sync`).
- **Other shared state:** `Overlay` (two mutexes), `BrowserHub` (one mutex), `SharedTabs` (one mutex: what the extensions last reported, of fixed size; written by the pipe's threads, read by the stages), `PauseSwitch` and `PhysicalInput` (atomics), `LiveDetail` (a flag for per-page live time).

## 6. Data flow

### From a sample to a segment

1. The sampler reads the foreground window, process, last physical input, audio, microphone, fullscreen and gamepad into one `Heartbeat`.
2. The time guard drops late samples and finds gaps and clock changes; presence knows away and pause.
3. The heartbeat becomes a `Draft`: who is in front, which passive signals there are. A browser's title is withheld. Then the stages add what they know: the browser stage the tab that the window shows (`BrowserTabs::attribute`) and the tabs that play, the video stage its signal, the background stage what each background layer records. Only names that passed the gate get an id.
4. The idle judge compares idle time with the app's threshold. Until it is crossed, samples count as active and are also kept as *pending*.
5. On crossing, the pending time is rewritten as `passive` or `afk` in one transaction. If that fails, the next write that works does it. The signals are sound, fullscreen, microphone and a playing video, filtered by the app's ticked signals, the lists and the passive cap.
6. The merger extends the open segment or closes it. Background layers are recorded separately.
7. Every 10 s the batch is written in one transaction.

### From the database to the screen

- **Stored time:** React calls a `stats_*` command; Rust queries with the stats reader and returns a DTO.
- **Live time:** time since the last settled write comes from a `LiveSnapshot`. Queries stop at the settled point (`untilMs`) and the live part is added on top: in TypeScript for the dashboard (`dashboard/live.ts`), in Rust for the tray, popup and overlay (`tracker_stats::TodayParts`). The Rust tests write cases with their totals to `dashboard/live.totals.json`; the UI tests must get the same from them.
- **Refresh:** the `live` event arrives every second. Stored stats are re-queried when the settled point moves, about every 10 s.

### Browser messages

Extension → `native-host` → pipe → `browser-conn`. The hub keeps connection status and answers (`hello_ack`, `status`); the same message, a `BrowserEvent`, updates `SharedTabs`, which the stages read at the next heartbeat. The protocol is length-prefixed JSON, at most 1 MiB per frame.

### Settings

They are rows in `settings(key, value)`. One entry per setting (`Setting` in `tracker_store::settings::table`) holds its key, type, default, limits, module and whether the UI may write it; reading, checking, writing and "back to default" come from it. `tracker-store` and `tracker-overlay` each list their own, `settings.rs` of the shell joins the lists and tests every key. A new setting is an entry, a place in the list and a case in that test.

The UI has one command to read them all (`settings_get`), one for what a new install starts with (`settings_defaults`, for "Reset") and one to write some of them (`settings_set`, all or none); its TypeScript type `Settings` is generated from the table. Both leave out what only the app writes, and the overlay's settings, which have commands of their own (`overlay_get`, `overlay_set`).

Every change goes the same way, `Tracker::change` in the shell: it is written with the one open write connection, and then a new `Config` goes to the collector, which uses it from the next heartbeat on. The same for the kind, threshold and signals of an app: these stay in the database, and with a new `Config` the idle judge reads them again.

The overlay and stats read their own settings from the database when needed. The strip's "Active hours" choice is in the WebView's `localStorage`; `dashboard.strip_span` can fix what it starts with.

## 7. Start and stop

**Start** (a list of named steps in `boot/steps.rs`, run by `boot.rs`; the first step that fails ends the start and is logged by name): single-instance check → data folder → log → backup if the version changed → migrate and start the tracker → store the version → autostart for a new install → browser registration and pipe → overlay → emitter → tray → dashboard, unless started minimized.

**Stop:** `RunEvent::Exit` takes the runtime out of its mutex and stops it: events window, sampler, then a final flush by the collector.

## 8. UI

- **`App.tsx`** holds the screen, range and level. It renders the dashboard or Settings by a condition; there is no router. `ModulesProvider` (`shell/ModulesContext.tsx`) loads the Modules rows once, so every screen follows a switch at once.
- **UI modules** are folders in `src/modules/` (`core`, `browser`, `background`, `overlay`, `privacy`), each with a `manifest`: nav entries, Settings pages, cards on a Settings page and dashboard cards (`shell/manifest.ts`); a nav entry may bring its own screen (`Page`, as Privacy does). `modules/index.ts` lists them. A module is *in effect* when its Rust module is (`shell/modules.ts`, `isOn`); nav, Settings and the dashboard take what the manifests of the modules in effect bring. A dashboard card of a module that is off stays while the range holds its time (`hasData`). An ESLint rule (`moduleWalls` in `eslint.config.js`) stops a module from importing another, and the shell from importing anything of a module but `modules/index.ts`.
- **`Dashboard.tsx`** draws the cards by area (`summary`, `blocks`, `timeline`, `after`), each inside a `LiveProvider` and a `DashboardViewProvider` (range, today, seconds, Detailed). **Each card has its own query** (`useCardStats` with a `CardQuery` of `dashboard/cardQueries.ts`: what to ask, where the range ends, how to add the live time). The stored part is asked up to the live snapshot's settled point and asked again only when that moves (each 10 s flush), the range changes, or the poll says so (no live events for 5 s, then every 10 s). The three block cards share one ask (`once`). While an answer is in flight the last combined result stays.
- **Live time** is in a store outside React (`liveStore.ts`, fed by `LiveProvider` from the `live` events, `liveNow` and the window's focus). A card reads from it with `useLiveSelect`: it is drawn again only when what it selected is not `same` (`same.ts`) as before, so a tick draws the cards whose time moved, not all. `withLive.ts` has the adding as one function per part (summary, block, strips, background); the whole `withLive` is the oracle that `live.totals.test.ts` compares to the totals Rust writes.
- **`SettingsScreen`** lists the pages of the manifests; a page without a component is made of the cards that name it (Tracking). `SettingsProvider` loads the settings once for the cards of a page and saves a change for them (`change`).
- **Settings pages** share `settings/pageState.ts`: `usePage` (load, reload, refresh, error) and `useSave` (a change and its error), and the rows `SwitchRow` and `SliderField`. A page has no code of its own for saving or errors. A slider saves at each step, so the overlay follows the drag; its number shows the drag until the stored value has caught up.
- **`Nav.tsx`** goes through the manifests' nav entries. The PIN question and the detail level behind it are the shell's (`PinPrompt`, `usePin`), as the top bar and the privacy screen both ask.
- **`overlay/`** is a separate, small bundle that only listens to `overlay` events.
- **`api/`** holds one typed wrapper per command. Its types (`generated.ts`) are generated from the Rust DTOs.

## 9. What is fixed at build time

Features are wired by direct calls, not registered anywhere. These are the places that name them:

| What | Where |
|---|---|
| Signal sources | `PassiveSources` (`tracker-win`, `passive.rs`) and `Heartbeat` (`model/heartbeat.rs`); a yes/no signal is one more bit of `signals` |
| Services | A step of `boot/steps.rs`, and `apply` of the module host (`modules.rs`) |
| Commands | `generate_handler!` (`handler.rs`: the categories commands in a list of their own); each also in `command_names.rs`, from which the build makes its permission, and in the capability of the window that uses it. Tests compare the three |
| Kinds, states, layers | Enums in `model/` and `CHECK` constraints in migration 001 |
| Overlay widgets | One entry in the widget table (`tracker-overlay/src/table.rs`: items, rows, default place, module); what its items show is a small `fill` function. Settings, placing, the payload and the Widgets card read the table. In the UI: one component per widget in `src/overlay/widgets/`, listed in its `index.ts`; the panel widths arrive with the content as CSS variables |
| Dashboard cards, settings pages, navigation | The manifests of the UI modules (`app/src/modules/`) |

## 10. Always on, and switchable modules

The core works with every module off: which window is in front, keyboard and mouse input, active / AFK / away, pause, the database with backups, settings, statistics, tray and dashboard.

Four rules belong to the core, because **switching a module off must never make the app less private**:

1. A browser window's title is withheld by default. The browser module can only *add* a confirmed tab. With it off, browser time has no site and no title.
2. The privacy gate stands before storage and always runs, also with no rules.
3. Stored time that is marked hidden (possible from phase 6) stays hidden in every query. The filter is in the one place all statistics read from.
4. If a rule can't be read (for example, decryption fails), its time becomes "Private time". It is never stored in clear.

Privacy therefore has no switch (SPEC §6.7).

| Module | Needs | Uses if on | When off, this stops | Leaves the UI | Old data |
|---|---|---|---|---|---|
| **Browser** | – | – | Pipe threads and connections; host registration in HKCU is removed | Extension card, site line in the overlay | Sites stay in all statistics |
| **Video** | Browser | – | Video no longer counts as passive; the extension is told to stop watching | Its switch is greyed out, with the reason | Passive time stays |
| **Sound** | – | Browser (sound per tab) | Listening to apps. Sound that a browser tab reports doesn't count either. Background layers stop too | Its options per app | Passive time stays |
| **Microphone** | – | – | The check whether an app uses the microphone. A call no longer counts as passive, so without input it becomes AFK, in games too | Its options per app | Passive time stays |
| **Fullscreen** | – | – | The fullscreen check | Its options per app | Passive time stays |
| **Gamepad** | – | – | Polling | – | Nothing of its own |
| **Background layers** | Sound | Browser (tabs) | Listing other windows; both layers | Background card, for ranges without such data | Shown for past days |
| **Overlay** | – | Browser (site line) | Hotkey, windows, session tracking | Its settings, apart from the switch | Nothing stored |
| **Categories** | – | – | Resolving activities into categories | Its screen and cards | Kept, not shown |

Reports are a module too: they need nothing and use categories; off, the screen and the notification are gone. The report itself is the crate `tracker-reports`, which only reads (over `tracker-stats` and `tracker-categories`).

Sound and Microphone are independent: a call counts with Sound off, and music counts with Microphone off. **Needs** is strict: without it the module is off. **Uses** is optional.

### Switching

The table is `tracker-base/src/modules.rs`. What the owner chose (`modules.<id>`; the overlay keeps `overlay.enabled`) and what is in effect are separate: switching the browser off also stops video, and switching it on again brings video back if it was on. One pure function computes the set in effect.

```mermaid
sequenceDiagram
  participant UI as Settings
  participant H as Module host (shell, modules.rs)
  participant S as Sampler
  participant E as Collector
  UI->>H: modules_set(background, off)
  H->>H: store the choice, compute what is in effect
  H->>S: the new set, read at the next tick
  H->>H: stop or start services (browser)
  S->>E: Heartbeat, which carries the set
  E->>E: end the open time of a module that is off
  H-->>UI: the rows of the page
```

The set that was in effect **when a sample was taken** decides about it, so a switch never rewrites earlier time. This covers pending time too.

### How a module plugs in

| Way in | Job | Used by |
|---|---|---|
| A bit in `Heartbeat::signals` | Its signal, read on the sampler thread (`tracker-win`, `passive.rs`); a module that is off makes no Windows call | Sound, microphone, fullscreen; gamepad and background layers add their own fields |
| `Stage` (trait) | Adds to the *draft* of a sample | Browser, video, background |
| The host's `apply` | Starts and stops threads and registry keys | Browser, video; the overlay has its own switch |
| A row of the table | Name, needs, uses, setting | All |

Stages write names (exe, title, site, URL) into a `Draft`. Only the privacy gate turns it into `Cleared` names, whose fields are private, and the dictionary accepts nothing else: **a stage that skips the gate doesn't compile.**

## 11. Seams for later, not built

- **Plugins.** `Draft`, heartbeat and stage results are plain data without pointers into our code, so a sandboxed WASM stage can be one more implementation of `Stage`. It would run before the gate, with a time limit and no network. The closed lists (states, layers, block names) stay closed until then.
- **Dashboard as a grid.** Each card in a manifest has an id, a component and its own query. A grid only needs to store positions by id.
- **Generated settings page.** The settings table already holds type, limits and default. Labels and help texts are what is missing.
