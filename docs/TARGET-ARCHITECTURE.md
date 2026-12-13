# Target architecture

Refactor step 3 (task R.3), 2026-12-12. The design; no code was changed. How it is built today: [`ARCHITECTURE.md`](ARCHITECTURE.md). Finding IDs (D1, A2, …): [`AUDIT.md`](AUDIT.md). Limits: [`QUALITY.md`](QUALITY.md).

**Status: decided on 2026-12-12, option C** ([section 9](#9-decisions)). The tasks are R.10–R.19 in [`TASKS.md`](TASKS.md).

## 1. Summary

- The runtime design is the same in every option: a small core that always runs, and modules that are switched on and off while the app runs. The options differ in **where the walls between the parts are, and who checks them**.
- **Chosen: option C, a mix.** Eight library crates along the lines that matter, so the compiler rules out cycles and reaching into another part. Small signals share one crate.
- The Collector is split into ten parts with one job each. All 96 of its tests stay and guard the split.
- Rough effort: 16–20 working days, in eight steps. The app works after each one.

| | A: modules in `tracker-core` | **C: mix (chosen)** | B: one crate per module |
|---|---|---|---|
| Library crates | 1 | 8 | about 16 |
| Cycles impossible | Only through a check of our own | Yes, by the compiler | Yes, by the compiler |
| Effort, rough | 14–17 days | 16–20 days | 24–30 days |
| Main risk | The walls erode again | Moving code twice if a wall is wrong | Much wiring for tiny modules |

## 2. What stays always on

The core works with every module off: which window is in front, keyboard and mouse input, active / AFK / away, pause, the database with backups, settings, statistics, tray and dashboard.

Four rules also belong to the core, because **switching a module off must never make the app less private**:

1. A browser window's title is withheld by default (task R.0.2). The browser module can only *add* a confirmed tab. With it off, browser time has no site and no title.
2. The privacy gate stands before storage and always runs, also with no rules.
3. Stored time that is marked hidden (possible from phase 6) stays hidden in every query. The filter is in the one place all statistics read from.
4. If a rule can't be read (for example, decryption fails), its time becomes "Private time". It is never stored in clear.

## 3. Modules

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
| *Privacy (phase 6)* | – | Browser (hide this site) | Only making new rules. **Existing rules keep working** ([decision 2](#9-decisions)) | Rules page, "Hide…" entries | Hidden names stay hidden |
| *Categories (phase 7)* | – | – | Assigning categories | Its page, the category card | Kept, not shown |
| *Reports (phase 7)* | – | Categories | – (only reads) | Its page | Nothing stored |

Sound and Microphone are independent: a call counts with Sound off, and music counts with Microphone off.

**Needs** is strict: without it the module is off. **Uses** is optional: background layers without the browser module still record apps, only no tabs.

### Switching

- Each module has one stored switch, `modules.<id>`. The overlay keeps its existing `overlay.enabled`. An upgrade leaves everything on that is on today.
- What the owner chose and what is in effect are separate. Switching the browser off also stops video; switching it on again brings video back if it was on.
- One pure function computes the modules in effect from the choices and the table. It is easy to test for every combination.

```mermaid
sequenceDiagram
  participant UI as Settings
  participant H as Module host
  participant E as Collector thread
  participant S as Sampler / services
  UI->>H: background = off
  H->>H: store the choice, compute what is in effect
  H->>E: Modules(set, time T)
  E->>E: end the module's open time at T, drop its state
  H->>S: stop the source or service, wait for its threads
  H-->>UI: modules-changed
```

Switching on runs the other way: first the service, then the collector. The set that was on **when a sample was taken** decides about it, so a switch never rewrites earlier time. This covers pending time too.

## 4. The runtime, the same in all options

```mermaid
flowchart LR
  subgraph Sampler["Sampler thread, 1 Hz"]
    W[window, input<br/>core] --> HB[Heartbeat]
    SRC["Sources of modules:<br/>sound, microphone, fullscreen,<br/>gamepad, background"] --> HB
  end
  HB --> G
  subgraph Collector["Collector thread"]
    G[TimeGuard] --> P[Presence] --> ST["Stages of modules:<br/>browser, video, background"]
    ST --> GATE{{Privacy gate<br/>core}}
    GATE --> D[Dictionary] --> J[IdleJudge] --> T[Tracks] --> JR[Journal]
    T --> LV[LiveView]
  end
  JR --> DB[(SQLite)]
  DB --> Q[Statistics]
  LV --> Q
  Q --> UI[Dashboard, tray, overlay]
```

### Four ways a module plugs in

| Seam | Job | Used by |
|---|---|---|
| `Source` (trait) | Adds its signal to the heartbeat, on the sampler thread. Exists only while its module is on | Sound, microphone, fullscreen, gamepad, background (list of windows) |
| `Stage` (trait) | Adds to the *draft* of a sample: who is in front, passive signals, what plays beside it | Browser, video, background, later categories |
| `Service` (trait) | Owns threads, windows or registry keys; `start` and `stop` | Browser, overlay |
| Table entry (data) | Name, needs, uses, default, settings | All |

Each trait has several implementations, as CLAUDE.md asks. The core modules don't use them: window and input are called directly.

A heartbeat no longer has a field per signal (D3). It carries the window, the last input, a set of signal bits and the list of audible windows. A new signal is a bit and a source.

The pipe thread and the browser stage share the last reported tabs through one small lock. The collector's channel then needs no browser messages, and the core doesn't know the browser module. The reported state has a fixed size, so nothing piles up while tracking is paused.

### The privacy gate

Stages write names (exe, title, site, URL) into a `Draft`. Only the gate can turn it into a `Cleared` sample, because the fields of that type are private. The dictionary, the only code that gives names an id in the database, accepts nothing else. **A stage, or later a plugin, that skips the gate doesn't compile.** Background layers pass the same gate.

Until phase 6 the gate only handles incognito windows. Task 6.2 adds the rules there.

### The Collector, split (D1, D2)

Built in R.12, with one difference: the gate has no state until phase 6, so it is a function and `Collector` has nine fields.

Each of today's 27 fields has exactly one new owner:

| Part | Its one job | Takes over |
|---|---|---|
| `TimeGuard` | Late samples, gaps, clock jumps: is this sample usable? | `last_event`, `suspended_at`, `prev_hb` |
| `Presence` | Away and paused; coming back counts as input | `away`, `paused`, `input_floor_ms` |
| `Stages` | Runs the stages of the modules that are on, in a fixed order | `browsers`, `front_tab` (move into the browser stage and the draft) |
| `Gate` | Draft → cleared sample | – (new) |
| `Dictionary` | Names → ids, with the caches | `window`, `tab`, `allowlist` |
| `IdleJudge` | Active, passive or AFK; pending time and how to rewrite it | `state`, `pending`, `rules`, `passive_cap_ms`, `idle_logged` |
| `MainTrack` | The open `main` segment; never an overlap | `merger`, `floor_ms`, `written_end_ms` |
| `SideTracks` | The open segments of the background layers | `bg_watch`, `bg_audio` |
| `Journal` | Batches, transactions, what is settled | `store`, `unwritten`, `last_flush_mono`, `stored_until_ms` |
| `LiveView` | Focus, sessions, the snapshot for the UI | `focus`, `sessions` |

`Collector` itself keeps these ten fields and only the order of the calls (limits: 12 fields, 15 methods). `LiveView` builds its snapshot from what the tracks and the journal hand it, not from their private fields.

Two errors are solved on the way:

- **R5:** `IdleJudge` returns the rewrite as a plan. The pending time is dropped only after the journal has stored it.
- **Settled time** gets a single owner, the `Journal`. Today three places compute it.

### Settings (A5)

Built in R.13.

One table describes each setting: key, type, default, limits, module. From it come reading, checking, writing and "back to default". There is one command to read all and one to write one.

A change reaches the tracker in **one** way: a new `Config` value sent to the collector, at once. The 10-second re-read and "only after a restart" go away. All writes use one open connection, so a slider no longer opens the database at each step (P4).

### Reading (P2, P3, C1, D5)

- All commands are async and do database work on Tauri's blocking threads. There are two read connections: one for the live emitter, one for commands.
- Waiting for a snapshot no longer holds the runtime's lock (R4).
- All statistics read from one definition of "time that counts": which block, which layer, what is hidden. Privacy and categories add to it once.
- "Used today" (stored + live) is one Rust function for the tray, popup and overlay. The dashboard keeps its own addition for any range, checked against results that the Rust tests write.

### Shell and UI

- **Commands** are split by module (A7). A command of a switched-off module returns the error `module_off`. Tauri's command manifest gives each window only its own commands, so the overlay can no longer change settings (Z1, O3).
- **Startup** becomes a list of named steps with tests for order and failure (S4).
- **UI modules** are folders with one manifest: navigation entry, settings page, dashboard cards. Nav, Settings and Dashboard go through the list, filtered by the modules in effect. A card shows old data if the range has some.
- **An ESLint rule** stops a UI module from importing another; shared parts are in `shared/`. Each module owns its CSS (U8).
- **Settings pages** use one hook for loading, saving and errors, and one row component (A8).
- **Overlay widgets** are a table in Rust plus one component each. Sizes are defined in Rust and sent with the payload as CSS variables (A4, C11).

## 5. Options

### A: modules inside `tracker-core`

```mermaid
flowchart TD
  shell[app/src-tauri] --> core
  host[native-host] --> core
  subgraph core[tracker-core: one crate]
    engine --> base
    browser --> base
    overlay --> stats --> store --> base
    win --> base
    engine --> store
  end
```

Folders with narrow `pub(super)` visibility and one public face per module. Rust doesn't forbid cycles inside a crate, so `code-shape` gets a list of allowed imports and `check:all` enforces it.

- **For:** least moving; one build unit; a wrong wall is cheap to move.
- **Against:** the key promise rests on our own check, which sees `use` lines and paths but can be fooled by re-exports or macros. Test code and `pub(crate)` stay a temptation. `native-host` still depends on everything.

### B: one crate per module

```mermaid
flowchart TD
  shell[app/src-tauri] --> all["browser · video · sound · fullscreen · gamepad · background ·<br/>overlay · privacy · categories · reports"]
  shell --> engine
  all --> base & store & stats & win
  engine --> store --> base
  stats --> store
  win --> base
```

- **For:** the strictest walls, every module alike, closest to later plugins.
- **Against:** gamepad and fullscreen are a few hundred lines or less, and each would need a manifest, an interface and its own place in the checks. Types that only two modules share drift into `base`, which becomes the new god object. Every refactoring across modules touches several crates.

### C: mix (chosen)

```mermaid
flowchart TD
  shell["app/src-tauri<br/>puts everything together"] --> engine & browser & overlay & signals & win & stats
  host[native-host] --> browser
  engine --> store
  overlay --> stats
  stats --> store
  browser --> win
  win --> signals
  store --> base
  signals --> base
  engine -.-> base
  stats -.-> base
  overlay -.-> base
  browser -.-> base
  win -.-> base
```

| Crate | Holds | May not use |
|---|---|---|
| `tracker-base` | Model, clock, errors, module table, the traits, `Draft`, snapshot types, site and URL rules, browser list | Anything else of ours |
| `tracker-store` | Schema, migrations, repository, settings, backup | Engine, modules |
| `tracker-stats` | Queries, stored + live | Engine, modules |
| `tracker-engine` | Collector parts, gate, threads, channel | Modules, Win32, statistics |
| `tracker-win` | All Win32 code; the only crate where `unsafe` is allowed | Engine, store |
| `tracker-signals` | The logic of sound, microphone, fullscreen, gamepad, input and background | Engine, Win32, store |
| `tracker-browser` | Protocol, hub, pipe server, registration, tab attribution, video | Engine, overlay |
| `tracker-overlay` | Widgets, places, hotkey, session rule | Engine, browser |

Only the shell knows all of them. The engine gets its sources and stages from there, so it never names a module. That ends the cycle runtime ⇄ Win32 (A2) and frees statistics and overlay from the collector (A3). Privacy starts inside the engine, at the gate, and becomes a crate in phase 6 if it grows; categories and reports get one each in phase 7.

- **For:** the walls that the audit found broken are checked by the compiler, and the rest isn't paid for. `unsafe` is confined by `#![forbid(unsafe_code)]` everywhere else. `native-host` no longer depends on SQLite (the shared error type has to let go of it first).
- **Against:** inside `tracker-signals` the walls are only visibility, as in A. More manifests, and the version must be set in one place (`workspace.package`).

## 6. Comparison

| | A | C | B |
|---|---|---|---|
| **Tests** | Stay where they are | Move with their code. Collector tests need a small shared `test-support` feature for stages | As C, plus a set of fakes per crate |
| **Memory and CPU** | Same | Same | Same |
| **Build time** | As today | Little change expected | More linking of test programs |
| **Phase 6** | Rules go into the gate. Nothing but our check stops a shortcut | Rules go into the gate. `Cleared` is guarded across crates | As C |
| **Phase 7** | Categories are a stage and a filter | Same, own crates | Same |
| **Plugins later** | Same traits; the boundary has to be drawn first | `tracker-base` is close to what a plugin would see | Closest |
| **Going back** | – | Merging a crate back is mostly moving files | Same, more of them |

**Facts behind this** (measured 2026-12-12, this PC):

- After a change in the collector, `cargo check` takes 1.9 s and building all tests 9 s. Build time is no reason for or against crates.
- The release build already optimizes across crates (`lto = true`), so crates cost nothing at runtime. Calls through a trait happen a few times per second.
- The 96 collector tests use only its public functions and one private field, `store`. They survive the split almost unchanged (T7 is smaller than the audit feared).

**Expected gain at runtime:** a switched-off module costs nothing. How much sound, gamepad and background cost today has never been measured (P9); it will be before step 5.

## 7. Way there (option C)

Each step is a group of small tasks with their own commits; the app works and `check:all` passes after each. Sizes as in the audit: S up to half a day, M one to three days, L more.

| Step | Tasks | Does | Size | Solves |
|---|---|---|---|---|
| 1. Safety net | R.10 | Collector tests into their own file. Random days are recorded with today's collector, and every later one must give the same rows. Large-history test | M | T4 |
| 2. Crates | R.11 | Moves only: base, store, stats, win, signals, browser, overlay, engine. One browser list. The spec is split the same way | M | A2, A3, A6, C5 |
| 3. Collector | R.12 | Split into the ten parts; draft, gate, stages | L | D1, D2, S7, R5 |
| 4a. Settings | R.13 | Settings table, one way to apply | M | A5, P4 |
| 4b. Reading | R.14 | Async commands, two readers, one definition of counted time, permissions per window | L | P2, P3, R4, C1, D5, S5, O3, Z1 |
| **Release 0.5.1** | R.14.5 | Runs on the owner's PC for a while | – | – |
| 5. Modules | R.15 | Module table and host, sources, stop for pipe and registration, switches | L | A1, D3 |
| 6. Shell | R.16 | Commands by module, typed commands, startup steps, DTO copies removed | M | A7, C2, C4, S4 |
| 7. UI | R.17 | Manifests, settings hook and rows, components and CSS split, tokens | L | A8, S1, S2, S11, U6, U8, T1 |
| 8. Overlay widgets | R.18 | Table of widgets, sizes from Rust | M | A4, C11 |

R.19 collects the loose ends and ends with release 0.5.2. Permissions per window were planned for step 6; they stay in step 4b.

Phase 6 needs steps 1–4, because the gate and the single definition of counted time are what it builds on. It comes after all eight steps ([decision 3](#9-decisions)), so privacy starts as a module with its own switch (R.15.7, done in phase 6).

**Option A** drops most of step 2 and adds the import check. **Option B** makes steps 2 and 5 about twice as large.

### Risks

| Risk | Answer |
|---|---|
| The Collector split changes what is recorded | Step 1 comes first: old tests, property test, and random days recorded with the old collector. Because its results are kept in a file, the old collector doesn't have to stay in the code |
| Stopping the pipe server hangs: it waits without a timeout today (R7) | Step 5 makes these waits cancellable first, with a test that switches 100 times |
| A switch at a bad moment (pending time, away, paused) | The property test switches modules at random and checks for overlaps and for rows of a module that is off |
| An old extension keeps trying to connect | It shows "not running", as without the app. Newer ones learn "switched off" before the pipe closes |
| Someone goes back to an older version | Already impossible from the next release to 0.5.0 or older (migration 003). Steps 1–8 plan no further schema change, and older code ignores settings it doesn't know |
| The refactor takes much longer than thought | Each step stands alone; after step 4 (release 0.5.1) we can stop and do phase 6 |

### Seams for later, not built now

- **Plugins.** `Draft`, heartbeat and stage results are plain data without pointers into our code, so a sandboxed WASM stage can be one more implementation of `Stage`. It would run before the gate, with a time limit and no network. The closed lists (states, layers, block names) stay closed until then.
- **Dashboard as a grid.** Each card in a manifest has an id, a component and its own query. A grid only needs to store positions by id.
- **Generated settings page.** The settings table already holds type, limits and default. Labels and help texts are what is missing.

## 8. Every high and medium finding

**Already fixed:** L1, O1, P1, P5, R1, R6, R10, T3, X4. R2 in part: panics are logged.

**Solved by the design** (step in section 7):

| Findings | By |
|---|---|
| D1, D2, S7, R5 | Collector in ten parts (3) |
| D3 | Sources and signal bits (5) |
| D5, C1, S5 | One definition of counted time, one "used today", queries split into steps (4b) |
| A1 | Modules (5) |
| A2, A3, A6, C5 | Crates (2) |
| A4, C11 | Widget table (8) |
| A5, P4 | Settings table, one write connection (4a) |
| A7, S4 | Commands by module, startup steps (6) |
| Z1, O3 | Permissions per window (4b) |
| C2 | Core types are sent as they are, without DTO copies (6) |
| C4 | The row key is made in Rust only and sent with each row (6) |
| A8, S1, S2, U6, U8 | UI modules, settings rows, CSS by module with tokens (7) |
| S11 | Files are split in the step that touches them; the baseline shows what is left (2–8) |
| P2, P3, R4 | Async commands, two readers, no waiting under a lock (4b) |
| T1, T4 | UI tests (7), large-history test (1) |

**Handled in a task** (low findings too: [`AUDIT.md`](AUDIT.md#where-each-finding-goes)):

| Findings | Task |
|---|---|
| R2, O2 (restart after a panic, limit of the write buffer) | 7.9. Needs a decision there: release builds end on a panic today, so a restart means changing that or restarting the process |
| O8, X5 (release checks on a fresh PC, antivirus, README) | P.4 |
| S3, P6 (`smoothBars`) | R.17.4 |
| U2, U3, U4 (keyboard and contrast) | R.17.8 |
| P9 (memory and CPU never measured for phases 4 and 5) | R.15.1, first in step 5 |
| T2 (startup, registration) | R.15.5, R.16.3 |
| L2 (`chrono` is unmaintained) | R.19.2 |

## 9. Decisions

Made by the owner on 2026-12-12.

1. **Option C,** the mix of eight crates.
2. **Privacy off: existing rules keep working.** Off only removes the rules page, the "Hide…" entries and new rules. A rule stops only when it is deleted, with the PIN. So switching the module off never makes anything visible, and no rule can be paused.
3. **Order** (changed by the owner twice on 2026-12-13; before, phase 6 came between steps 4 and 5, then the guide after 0.5.2):
   1. Steps 1–4, release 0.5.1, then the developer guide (D.1).
   2. Steps 5–8, the guide checked against the final code (D.2), release 0.5.2. The owner reads the guide.
   3. Testing (T.1) and fixes (F.1).
   4. Design sessions: categories (7.0), privacy (6.0), pages (DS.1).
   5. Phase 6, phase 7, MVP.

   The price: privacy comes later. The gain: it is built once, on the finished module system.
4. **Sound and Microphone are two modules** with two switches. Background layers need only Sound.

The steps are tasks in [`TASKS.md`](TASKS.md). The rules for modules are in SPEC §1.2, §6.7 and §9.7, marked as planned until step 5 builds them.
