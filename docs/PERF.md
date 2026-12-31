# Performance measurements

Budget (SPEC §0): < 50 MB RAM for the app process with the dashboard and
the overlay closed, < 0.5 % average CPU of one core.
Memory is the private working set (Task Manager's "Memory" column) of the
app process and every WebView2 process under it.

## Guard for the refactor (task R.10.5)

Owner (Dec 13): no step may make anything measurably slower without the owner
knowing. **Old and new build are measured in turns on the same data**, not
against the numbers below: those also depend on what else the PC does.

**When** (owner, Dec 13; before, it was after every step):

| When | What |
| --- | --- |
| Before release 0.5.1 (after step 4b) and before 0.5.2 | Full run, `pnpm perf run`. The run before 0.5.1 is the reference from then on |
| After step 5 (modules) | A quick one: the Win32 sample and the idle app, for what the signals cost (with R.15.1) |
| After other steps | Nothing |

A task whose goal is speed still shows its own numbers (`pnpm db:measure`).

```
pnpm perf save <label>       # builds this commit, keeps its programs in target/measure/
pnpm perf run before <label> # ticks, queries, then the running app; about 25 min for two
pnpm perf app before <label> # only the running app
```

- The build `before` is the code before step 2 (R.10.4). It stays in
  `target/measure/`, together with a copy of the dev database from that day
  (`source.db`); `cargo clean` deletes both. To build it again: check out the
  commit of R.10.5.
- **The measured app** has its own identifier, so it runs next to the dev and
  the installed app. Its data folder starts as `source.db` repeated to a year
  and is deleted afterwards. It registers no native host and has no autostart.
- **Each case** runs 3 times: 15 s to settle, then 30 s measured. Don't compile
  meanwhile. Dashboard and overlay appear on the screen.

**Baseline, 2026-12-13,** i5-11400F, the same build measured twice; the
difference between the columns is chance:

| | First | Second |
| --- | --- | --- |
| Collector tick, writes in memory and live snapshot included | 2.7 µs | 2.9 µs |
| One Win32 sample | 3.6 ms | 3.6 ms |
| Dashboard refresh, today, 1 year | 3.0 ms | 2.6 ms |
| Dashboard, a day in the middle, 1 year | 39 ms | 41 ms |
| Dashboard, the first day, 1 year | 75 ms | 88 ms |
| Blocks, last 30 days, 1 year | 7.8 ms | 8.2 ms |
| Overlay, 10 ticks between two writes, 1 year | 1.3 ms | 1.1 ms |
| Idle rewrite (cut 3 min), 1 year | 0.04 ms | 0.04 ms |
| 1,000 new rows, 1 year | 9.5 ms | 9.6 ms |
| Idle in the tray: memory, CPU of one core | 3.8 MB, 0.15 % | 3.9 MB, 0.25 % |
| Overlay | 84 MB, 1.3 % | 86 MB, 1.7 % |
| Dashboard | 109 MB, 3.4 % | 110 MB, 1.9 % |
| Dashboard and overlay | 135 MB, 2.7 % | 136 MB, 6.3 % |

- **What counts as slower:** ticks and queries more than 20 %, memory more than
  5 %, idle CPU above 0.5 %, in two runs one after the other.
- **CPU with a WebView open can't be compared:** single runs of the same build
  went from 2 % to 47 %. The script therefore also gives the CPU of the app
  process alone, which is where our Rust code runs.
- **One Win32 sample takes 3.6 ms,** not the "about 1 ms" the project rules aim
  for. This was so before the refactor. It is 0.4 % of one core; which source
  it is measured in R.15.1 (P9), below: it is the audio listing.

**After step 2 (R.11.1–R.11.4), 2026-12-13:** nothing measurably slower. Old and
new build in turns; year-sized data unless noted.

| | Before | After step 2 |
| --- | --- | --- |
| Collector tick | 2.6 µs | 3.0 µs (repeats: 2.5–2.6 and 2.6–2.8) |
| One Win32 sample | 3.3 ms | 3.3 ms |
| Dashboard refresh, today | 2.6 ms | 2.6 ms |
| Dashboard, a day in the middle | 38 ms | 39 ms |
| Dashboard, the first day | 75 ms | 80 ms (repeats: 70–72 and 70–71) |
| Blocks, last 30 days | 8.3 ms | 7.8 ms |
| Overlay, 10 ticks between two writes | 1.2 ms | 1.2 ms |
| 1,000 new rows | 10.2 ms | 10.2 ms |
| Idle in the tray: memory, CPU of one core | 3.7 MB, 0.05 % | 3.6 MB, 0.05 % |
| Overlay: memory, CPU of the app process | 83 MB, 0.20 % | 83 MB, 0.15 % |
| Dashboard | 104 MB, 0.15 % | 103 MB, 0.25 % |
| Dashboard and overlay | 132 MB, 0.31 % | 136 MB, 0.15 % |

On the small database as recorded, some queries were over the 20 % limit in the
first run. Three repeats cleared all but "detail of one row"; ten more gave
0.23 ms for both builds.

Size of `native-host.exe`: 263 KB, before and after R.11.3: the linker had already dropped the unused SQLite code. Compare only hosts built by `pnpm tauri build` (static C runtime); a plain `cargo build` gives 168 KB.

**After step 3 (R.12.1–R.12.6), 2026-12-13:** nothing measurably slower by the
limits above. Old (before step 2) and new build in turns; year-sized data unless
noted.

| | Before | After step 3 |
| --- | --- | --- |
| Collector tick | 2.7 µs (repeats: 2.7–3.1) | 2.9 µs (repeats: 2.9–3.1) |
| One Win32 sample | 3.4 ms | 3.4 ms |
| Dashboard refresh, today | 2.7 ms | 2.7 ms |
| Dashboard, a day in the middle | 41 ms | 38 ms |
| Dashboard, the first day | 73 ms | 75 ms |
| Blocks, last 30 days | 7.5 ms | 7.3 ms |
| Overlay, 10 ticks between two writes | 1.2 ms | 1.2 ms |
| Idle rewrite (cut 3 min) | 0.05 ms | 0.04 ms |
| 1,000 new rows | 9.0 ms | 9.1 ms |
| Idle in the tray: memory, CPU of one core | 3.9 MB, 0.25 % | 4.0 MB, 0.25 % |
| Overlay: memory, CPU of the app process | 83 MB, 0.25 % | 83 MB, 0.25 % |
| Dashboard | 106 MB, 0.20 % | 107 MB, 0.25 % |
| Dashboard and overlay | 132 MB, 0.40 % | 131 MB, 0.30 % |

The tick is about 0.15 µs (5 %) slower on average over five repeats, at one tick
per second. Likely from the draft, which copies the tab's names once per tick.

**After step 4a (R.12.7, R.13.1, R.13.2), 2026-12-13:** nothing slower. Three
builds in turns, so "before" differs a little from the table above.

| | Before step 2 | After step 3 | After step 4a |
| --- | --- | --- | --- |
| Collector tick, average of 5 repeats | 2.8 µs | 3.0 µs | 2.8 µs |
| One Win32 sample | 3.2 ms | 3.2 ms | 3.2 ms |
| Dashboard refresh, today | 2.5 ms | 2.8 ms | 2.6 ms |
| Dashboard, a day in the middle | 37 ms | 36 ms | 36 ms |
| Dashboard, the first day | 70 ms | 70 ms | 69 ms |
| Blocks, last 30 days | 7.4 ms | 7.1 ms | 6.9 ms |
| Overlay, 10 ticks between two writes | 1.2 ms | 1.2 ms | 1.1 ms |
| 1,000 new rows | 12.8 ms | 8.3 ms | 9.0 ms |
| Idle in the tray: memory, CPU of one core | 3.9 MB, 0.05 % | 3.8 MB, 0.00 % | 4.1 MB, 0.10 % |
| Overlay: memory, CPU of the app process | 83 MB, 0.30 % | 83 MB, 0.20 % | 83 MB, 0.25 % |
| Dashboard | 102 MB, 0.25 % | 100 MB, 0.20 % | 103 MB, 0.25 % |
| Dashboard and overlay | 127 MB, 0.45 % | 127 MB, 0.35 % | 124 MB, 0.40 % |

One step of the opacity slider takes about 2 ms from the window to the database
and back (71 steps in 155 ms), over the connection that stays open.

**Before release 0.5.1 (after step 4b, R.14.4), 2026-12-13: the reference from
now on.** The owner didn't touch the windows. Full run, then five runs of the
queries (median), four of the tick and two of the app in all; year-sized data.

| | Before step 2 | 0.5.1 |
| --- | --- | --- |
| Collector tick | 2.9 µs | 2.8 µs |
| One Win32 sample | 3.5 ms | 3.5 ms |
| Dashboard refresh, today | 2.6 ms | 2.8 ms |
| Dashboard, a day in the middle | 37 ms | 1.1 ms |
| Dashboard, the first day | 72 ms | 0.8 ms |
| Blocks, last 30 days | 7.3 ms | 8.4 ms |
| Detail of one row, today | 0.22 ms | **0.32 ms** |
| Overlay, 10 ticks between two writes | 1.2 ms | 1.3 ms |
| 1,000 new rows | 12.4 ms | 10.2 ms |
| Idle in the tray: memory, CPU of one core | 3.8 and 4.0 MB, 0.05 and 0.20 % | **4.2 and 4.3 MB**, 0.25 and 0.15 % |
| Overlay: memory, CPU of the app process | 83 and 83 MB, 0.20 and 0.25 % | 84 and 83 MB, 0.35 and 0.25 % |
| Dashboard | 102 and 101 MB, 0.15 and 0.10 % | 100 and 101 MB, 0.25 and 0.15 % |
| Dashboard and overlay | 125 and 125 MB, 0.30 and 0.40 % | 127 and 127 MB, 0.50 and 0.25 % |

Two values are over the limits in both runs, both small: opening a detail list
takes 0.1 ms longer, once per click (one definition of counted time, R.14.2), and
the idle app uses 0.3–0.4 MB more, probably the second read connection (R.14.1).
One refresh of 4.6 ms in the first run didn't come back in four repeats.

The numbers with a window open (overlay, dashboard) in the tables before 0.5.1 may be
too low: the owner minimized the app's windows a few times during some of the
runs.

**Release 0.5.2 (R.19.4), 2026-12-23, against 0.5.1** (the build `step4b`): all
of the refactor after step 4. Measured after the release was installed. Full
run, then five runs of ticks and queries (median). The PC was not touched;
music played in the background. Year-sized data.

| | 0.5.1 | 0.5.2 |
| --- | --- | --- |
| Collector tick | 2.7 µs | 2.7 µs |
| One Win32 sample | 3.3 ms | 3.3 ms |
| Dashboard refresh, today | 2.8 ms | 2.9 ms |
| Dashboard, a day in the middle | 1.1 ms | 1.1 ms |
| Dashboard, the first day | 0.8 ms | 0.8 ms |
| Blocks, last 30 days | 8.0 ms | 8.4 ms |
| Detail of one row, today | 0.32 ms | 0.35 ms |
| Overlay, 10 ticks between two writes | 1.3 ms | 1.3 ms |
| 1,000 new rows | 9.4 ms | 8.8 ms |
| Idle in the tray: memory, CPU of one core | 4.1 MB, 0.15 % | 4.3 MB, 0.15 % |
| Overlay: memory, CPU of the app process | 81 MB, 0.25 % | 80 MB, 0.15 % |
| Dashboard | 100 MB, 0.20 % | 99 MB, 0.20 % |
| Dashboard and overlay | 124 MB, 0.41 % | 124 MB, 0.25 % |

Nothing is over the limits. The single first run showed some parts of the
dashboard refresh 40-80 % slower (sites, strip, blocks); five repeats didn't
show it again.

## What each signal costs (task R.15.1, P9, 2026-12-22)

`pnpm perf sources` (release build, i5-11400F, nothing else started). Two
parts: one tick of each source alone (600 ticks, one second apart in the
sampler's own time), and a small process that samples only the chosen sources
once a second for 30 s (3 runs, median). The audio sessions are listed every
2 s, so the mean is what the CPU pays; a median would show either the cheap or
the dear tick.

| Source alone | Mean per tick | Longest tick |
| --- | --- | --- |
| Foreground window | 5 µs | 0.9 ms |
| Keyboard and mouse (`GetLastInputInfo`) | 0.1 µs | 5 µs |
| Fullscreen | 4 µs | 0.4 ms |
| Gamepad (XInput, 4 slots) | 18 µs | 0.09 ms |
| Sound | 2.7 ms | 17 ms |
| Microphone | 2.0 ms | 8 ms |
| Background layers | 3.4 ms | 19 ms |
| All together | 3.0 ms | 17 ms |

| Sampled once a second | Memory | CPU of one core |
| --- | --- | --- |
| Nothing (the process alone) | 1.3 MB | 0.00 % |
| Window and input | 1.3 MB | 0.00 % |
| + fullscreen | 1.3 MB | 0.00 % |
| + gamepad | 1.3 MB | 0.00 % |
| + sound | 1.6 MB | 0.26 % |
| + microphone | 1.6 MB | 0.10 % |
| + background | 1.8 MB | 0.36 % |
| All | 1.8 MB | 0.36 % (0.21, 0.36, 0.47) |

CPU is read in steps of 10 ms over 30 s, so values below 0.1 % are noise.

**What it says**
- **Almost all of the Win32 sample is the audio listing.** Window, input,
  fullscreen and gamepad together cost under 30 µs a tick: nothing to save
  there, and no reason to give them a switch for speed.
- **The listing is one cost, not three.** `AudioSessions::update` lists the
  render sessions and reads the capture sessions in the same call
  (`audio.rs`, every 2 s), so Sound, Microphone and Background all pay for it.
  Microphone alone costs 2.0 ms of the 2.7 ms Sound costs. **For R.15.3:** a
  switch for Microphone saves nothing today unless the capture read is split
  from the render listing; Sound off with Microphone off saves the whole
  ≈ 3 ms.
- **Since R.15.3 this is split:** `AudioSessions::update` lists the render
  sessions only while Sound is on and reads the capture sessions only while
  Microphone is on, and lets go of what is off. So with Sound off and
  Microphone on a tick costs the microphone's ≈ 2 ms; with both off, nothing.
  The numbers above are from before the split.
- **The dear tick is every 10 s:** the process snapshot for the parents
  (`parents()`) is the longest tick, 17–19 ms, once in ten ticks.
- **The meter read in between** (`GetPeakValue` per session) is cheap.
- **Memory:** all sources together hold 0.5 MB over the bare process (COM and
  the session lists). Not worth a switch either.
- **Budget** (SPEC §0, 50 MB, 0.5 % of one core): the sampling of everything
  is 0.3–0.4 % of one core, so it alone takes most of the CPU budget. The
  idle app in the tray stays inside it in the reference above (4.2 MB,
  0.15–0.25 %; the process in this table is the same sampler without the rest
  of the app, so the two don't add up). With the dashboard open the app is far
  over 50 MB (100 MB with WebView2): the budget is for the closed dashboard
  and overlay (SPEC §0).
- **Not measured here:** the whole app with a source switched off, because the
  switches come with R.15.2 and R.15.3. After R.15.3 the same table is run
  again; the quick run of step 5 is `pnpm perf app` plus this one.

## Long run of the installed app (task T.1.4, 2026-12-24)

0.5.4, the owner's normal use, 16:51–03:47 (about 11 h): in a voice call most of
the time, no gamepad, the overlay on from 19:07 to 23:46, one lock (6 min) and
one sleep (4 min). `pnpm longrun watch`, one sample a minute; CPU is of one
core, medians.

| Windows | Minutes | RAM median / max | CPU, whole tree | CPU, app process |
| --- | --- | --- | --- | --- |
| None (tray) | 133 | 3.6 / 7.2 MB | 0.18 % | 0.18 % |
| Dashboard and overlay | 274 | 108 / 155 MB | 3.7 % | 0.67 % |
| Dashboard (overlay off) | 234 | 86 / 129 MB | 2.8 % | 0.57 % |

Which windows were open is read from the log and the process count (8 and 7);
closing the dashboard under the overlay is not logged.

- **Budget** (SPEC §0, windows closed): met, 3.6 MB and 0.18 %.
- **No growth:** with both windows the memory settled at about 107 MB an hour
  after they opened and stayed there; with the dashboard alone it stayed at
  82–87 MB.
- **Rows:** 461, no overlaps, no holes over a minute; lock and sleep are *away*.
  No warnings or errors in the log.
- **CPU with windows open** (F.1.13). The 0.3-0.5 % in the release
  measurements above is **the app process alone**; here that was 0.57-0.67 %.
  The whole tree (2.8-3.7 %) is mostly WebView2 and matches the tree numbers of
  the 2026-12-13 baseline (1.3-6 %). Nothing to lower for the budget, which is
  for closed windows. The app process is a little higher than in the short
  runs; a full day of real rows is the likely reason, not measured apart.
- The first sample was negative (-5 %): a child process ended between two
  samples and its CPU time left the sum. Fixed: CPU is now summed by process.

## Long run with a game (task 7.9, 2026-12-30)

Commit `913f09e` (before 0.7.0) as a release build with its own data folder
(`pnpm perf save`), started with a copy of the dev data grown to a year
(66 MB). In the tray the whole time, no window and no overlay opened,
16:43–00:09 (7 h 26 min); an online game ran from 18:22. The installed app and
a voice chat program ran too. One sample a minute; CPU is of one core.

| While | Minutes | RAM max | CPU mean | CPU median / max |
| --- | --- | --- | --- | --- |
| Before the game | 96 | 5.3 MB | 0.20 % | 0.18 / 0.54 % |
| The game in front | 215 | 4.4 MB | 0.43 % | 0.43 / 0.78 % |
| All of it | 435 | 5.3 MB | 0.34 % | 0.33 / 0.78 % |

- **Budget** (SPEC §0, windows closed): met, but the CPU is close to its limit
  with a game in front. The means of the hours since the game started were
  0.26–0.47 %; single minutes go over 0.5 %. Why a game costs more than twice as
  much was not looked into. For the cost of each source see R.15.1 above.
- **No growth of memory:** 3–5 MB from start to end, one process, no restart.
- **Database:** 809 rows, the file grew by 0.16 MB; the WAL stopped at 4.2 MB.
- **Rows:** no holes over a minute, no overlaps on `main`. The background layers
  had 47, which §3.3 allows (several sources at once).
- **Log:** one warning, expected: this build has no native host beside it.

## What a game costs (task P.7, 2026-12-31)

The installed 0.7.0 in the tray, read from outside by thread (cycle counters),
two runs of 50 s in an online game; one mouse, a voice chat program running.

| Thread | CPU of one core |
| --- | --- |
| Sampler (almost all of it the audio sessions, R.15.1) | 0.22, 0.21 % |
| System events (Raw Input) | 0.11, 0.22 % |
| The rest | 0.09, 0.09 % |
| The app | 0.42, 0.53 % |

- **The mouse is a large part.** The events thread woke for every mouse message, about
  40 µs each. The game gave 45–78 messages a second in most 4 s samples; with
  the mouse almost still (5 a second) the thread took 0.02 %.
- **Fix:** the thread rests 500 ms after input and takes the messages together
  (`pump.rs`). Old and new side by side in the same game, 60 messages a second,
  two processes of each: **0.25 and 0.27 % before, 0.09 and 0.09 % after.**
- `pnpm perf sources` missed this: it had no events thread. The tool now takes
  `events` as a source.

The same without the game, three runs of 50 s, nothing playing:

| Thread | CPU of one core |
| --- | --- |
| Sampler | 0.05, 0.04, 0.04 % |
| System events | 0.00, 0.10 (mouse in use), 0.00 % |
| The app | 0.12, 0.21, 0.11 % |

- **The sampler costs 4–5 times more in the game because the game has sound.**
  To say whose sound it is, the app takes a snapshot of all processes (about
  400 here, 8 ms without the game) every 10 s, and lists the windows every 2 s;
  neither happens in silence.
- **Fix:** the snapshot is kept for up to 60 s while it knows the processes that
  sound (`ParentCache`). In silence nothing changes (0.10 % for all sources,
  old and new).
- **Not the cause:** the clock of the CPU (161 % of its base speed in the game,
  160–165 % without). Reading memory was about a third slower in the game,
  which adds a little to everything.

**After both fixes:** a release build beside the installed 0.7.0, at the same
time in the same game with sound, three runs of 40 s:

| CPU of one core | 0.7.0 | Fixed |
| --- | --- | --- |
| Sampler | 0.21, 0.21, 0.17 % | 0.12, 0.09, 0.12 % |
| System events | 0.22, 0.25, 0.19 % | 0.09, 0.10, 0.07 % |
| Both | 0.43, 0.46, 0.36 % | 0.21, 0.19, 0.20 % |

- **The two threads cost half as much.** The rest is not compared: the installed
  app also serves the browser (0.09–0.10 %), the measured one had none (0.02 %).
  With that rest the app would take about 0.3 % in a game (budget 0.5 %).
- What is left of the sampler's extra cost with sound was not split further.
- **`pnpm perf sources` read too high until now:** in its second part the clock
  of the process ran twice as fast, so the sources refreshed twice as often.
  The second table of R.15.1 has that error; the first does not. Corrected.

## Overlay (task 3.11, 2026-12-10)

Dev build (`pnpm tauri dev`, debug Rust, Vite dev server), Windows 11, two
monitors, 12 logical cores. Overlay with all items, 85 % opacity.

| Case | Processes | RAM |
| --- | --- | --- |
| Dashboard closed, overlay hidden | app only, no WebView2 | 6 MB |
| Dashboard closed, overlay shown | app + WebView2 (browser 25, GPU 19, utilities 10, renderer 33) | 98 MB |
| Dashboard open, overlay hidden | app + WebView2 with one renderer | 152 MB |
| Dashboard open, overlay shown | app + WebView2 with two renderers (the overlay's is ~28–31 MB) | 174–180 MB |

- **CPU, overlay shown, dashboard closed:** 281 ms over 30 s for the whole
  tree, 0.08 % of the machine.
- **Hidden means gone:** hiding (hotkey, auto-hide, switch off) destroys the
  window; with the dashboard closed no WebView2 process is left.
- **Decision (owner, after 3.11):** the WebView overlay stays. The 50 MB
  budget is for the app with the dashboard and the overlay closed; the
  overlay is opt-in and costs nothing hidden. A native Win32 window stays a
  fallback idea for later.

### Release build (2026-12-10)

`pnpm tauri build --config src-tauri/tauri.dev.conf.json --no-bundle`
(optimized, dev identifier so it uses the dev data), started with
`--minimized`: dashboard closed, overlay shown over a normal app.

| Case | Processes | RAM |
| --- | --- | --- |
| Overlay shown | app 7 + WebView2 (browser 25, GPU 18, utilities 9, renderer 17) | 78 MB |
| Overlay hidden | app only | ~6 MB |

- **CPU, overlay shown:** 828 ms over 60 s for the whole tree, about 1.4 %
  of one core (0.11 % of the machine): mostly the WebView repainting once a
  second.
- **Over a game session:** see task 3.12 below (AION2, borderless).

## Overlay widgets: window architecture (task 3.12, 2026-12-10)

Release build (dev identifier), dashboard closed, `--minimized`. RAM is the
private working set of the app and its WebView2 tree.

**Spike over a normal app** (3.11 page, all panels updating every second;
spike code not kept):

| Variant | RAM | Renderers |
| --- | --- | --- |
| 1 small window | 77 MB | 1 |
| 3 small windows | 110–112 MB | 3 |
| 1 full-screen transparent click-through window (1920×1040) | 76 MB | 1 |

App CPU was the same in all three (0.6–0.9 s per minute). DWM's CPU could
not tell them apart on a desktop in use (the no-app baseline alone swung
between 5 and 8 s per minute). `SHQueryUserNotificationState` was already
"busy" before the app started, so whether a full-screen topmost window
mutes notifications could not be seen on this PC.

**Picked: one small window per panel.** Each extra panel costs one
renderer (~17–20 MB), and only in Separate layout with several widgets on.
A full-screen window would save that, but:
- it covers the whole game, so the compositor blends a full-screen layer
  into every frame;
- it needs one window per monitor (with mixed DPI);
- in Move mode, or if click-through ever failed, it would block input on
  the whole screen.
Small windows keep the overlay's footprint to the panels themselves.

**Over a game** (AION2, borderless, in front the whole time; 2 min each):

| Layout | RAM | Renderers | CPU (whole tree) |
| --- | --- | --- | --- |
| Combined: A + B + C in one panel | 81 MB | 1 | 1.5 % of one core |
| Separate: A, B, C stacked at one corner | 120 MB | 3 | 2.6 % of one core |

Clicks went through to the game in both. No game frame-rate effect was
measured (no frame counter was used); a longer session with the game's own
FPS display is left to the owner.

## Queries on real data (tasks R.0.6 and R.0.7, 2026-12-12)

`pnpm db:measure` (release build, median of 15 runs) on a temporary copy of
the owner's prod database; prod was only read. The second data set repeats
the recorded days back to a year.

**Rows per day** (all layers): 119, 211, 568, 1,159, and 886 on the fifth day
up to 21:30. So about 1,000 a day in real use; the audit's synthetic year
assumed 3,200.

| Query | 5 days, before | 5 days, index | 1 year, before | 1 year, index |
| --- | --- | --- | --- | --- |
| Dashboard refresh, today | 3.0 ms | 1.7 ms | 182 ms | 1.6 ms |
| – strip | 0.6 ms | 0.3 ms | 30 ms | 0.3 ms |
| – blocks | 0.5 ms | 0.3 ms | 31 ms | 0.3 ms |
| Detail of one row, today | 0.3 ms | 0.1 ms | 29 ms | 0.1 ms |
| Idle rewrite (cut 3 min) | 0.2 ms | 0.04 ms | 32 ms | 0.05 ms |
| Blocks, last 30 days | 1.5 ms | 1.4 ms | 43 ms | 12 ms |
| Dashboard, a day 6 months ago | – | – | 100 ms | 65 ms |
| Dashboard, a day a year ago | – | – | 1 ms | 121 ms |
| 1,000 new rows | 23 ms | 14 ms | 9 ms | 11 ms |

The year has 271,000 rows: 33.5 MB before, 42 MB with the index.

- **Index** `seg_layer_end (layer, end_ms, start_ms)`, migration 003. Today
  no longer depends on the length of the history, and no longest segment has
  to be assumed.
- **The price:** the cost now grows with the age of the day that is looked
  at, instead of with the history before it. Opening a day from a year ago
  takes about 0.1 s.
- `(layer, end_ms)` alone was also tried: the same for today, 96 ms and
  159 ms for the two old days.
- The queries name the index (`INDEXED BY`): left alone, SQLite took the old
  one for the strip and read the whole year again.

### Old days (task R.14.2, 2026-12-13)

Queries now also stop at the first rows after the range, so a day costs the
same however long ago it was. A year of data (189,000 rows), three runs of
each build in turns:

| Query | Before | After |
| --- | --- | --- |
| Dashboard, the first day | 75 ms | 0.8 ms |
| Dashboard, a day in the middle | 38 ms | 1.1 ms |
| Dashboard refresh, today | 2.8 ms | 2.9 ms |
| Overlay, 10 ticks between two writes | 1.2 ms | 1.3 ms |
| Blocks, last 30 days | 7.4 ms | 8.5 ms |
| Detail of one row, today | 0.24 ms | 0.35 ms |

- `ANALYZE` and choosing the index by the age of the range weren't needed.
- **`seg_start` isn't needed (P8):** no query uses it. Without it the file is
  11 % smaller (26.4 instead of 29.6 MB), and all queries take the same time.
  It goes in phase 6's migration.

### Overlay and kept totals (task R.0.7)

**Overlay**, ten one-second ticks between two writes:

| Data | Before | Index | Index and kept totals |
| --- | --- | --- | --- |
| 5 days | 15.5 ms | 10.2 ms | 1.2 ms |
| 1 year | 1,360 ms | 10.0 ms | 1.4 ms |

So with a year of history the overlay's queries take 0.14 ms per second on
average instead of 136 ms. The overlay keeps its stored totals and queries
them again when the settled point moves (SPEC §9.10).

## Categories (task 7.1.3, 2026-12-26)

Release build on the owner's PC, a database file with 50,000 activities and
200 rules (`cargo test --release -p tracker-categories -- --ignored
--nocapture`). Budget (SPEC §5.3.3): under 1 s, no write transaction over
50 ms.

| What | Time |
| --- | --- |
| First classification of 50,000 activities | 308 ms |
| Saving a rule that moves all of them | 356 ms |
| Preview of a change | 304 ms |
| The check that nothing is new | 9 ms |

Rows are written 2,000 per transaction, so the 25 transactions of a full
recompute take about 10 ms each. The collector is not involved: it writes its
segments between them.

## Day strip smoothing (task R.17.4, S3, P6, 2026-12-23)

`smoothBars` (`app/src/dashboard/smooth.ts`) makes the coarser bars that the strip draws. The first version looked at every bar again for each short bar it absorbed, so a busy day was slow (a square of the number of bars). Now the bars are in a linked list and the short ones in a queue, which costs about n log n.

Same input as the test: 4,000 bars, a mix of slivers and long bars, run in Vitest (Node, release of the machine at that time, 30 runs after 5 warm-up runs):

| | Median | Slowest |
|---|---|---|
| `smoothBars`, 4,000 bars | 1.4 ms | 4.0 ms |

The bars are the same as the first version's on 700 random days (`smooth.test.ts` keeps that version as the reference). The test of the work counts queue steps, not time: four times the bars take under five times the steps.

## Screens beyond the day view, before (task 7.12.6, 2026-12-30)

`pnpm db:measure` on a copy of the dev DB (23 days, 21 k rows; grown to 365
days, 356 k rows), medians of the database work of each screen. The window's
drawing is not in them.

| What a screen asks for | Release, grown | Debug, as recorded |
| --- | --- | --- |
| Dashboard cards, day / week / month | 4 / 7 / 92 ms | 9 / 16 / 128 ms |
| Categories overview (one ask), day / week / month | 3 / 8 / 101 ms | 7 / 18 / 165 ms |
| The four Detailed cards, day / week / month | 14 / 29 / 303 ms | 42 / 78 / 575 ms |
| Timeline rows, one month | 73 ms | 120 ms |
| Report, one week | 63 ms | 169 ms |

A month in Detailed is the slow one: each of the four cards reads the month's
rows again, up to three cards ask for the same categories overview, and one
connection serves them one after another. Cards of a past range ask again
every 30 s though nothing in them can change.

## Screens beyond the day view, after (task 7.12.6, 2026-12-30)

Changed: the four Detailed cards read the range once between them; cards that
ask for the categories overview together share one ask, and the days of a
range come from one read; a past range is not asked again every 30 s;
libraries are optimized in dev builds too.

| What a screen asks for | Release, grown | Debug, as recorded |
| --- | --- | --- |
| Dashboard cards, week / month | 7 / 84 ms | 7 / 54 ms |
| Categories overview, week / month | 6 / 71 ms | 7 / 63 ms |
| The four Detailed cards, week / month | 7 / 80 ms | 12 / 89 ms |
| Timeline rows, one month | 74 ms | 73 ms |
| Report, one week | 60 ms | 75 ms |

A month in Detailed, all of it: about 0.7 s before, 0.24 s now (release,
grown); 1.2 s before, 0.2 s now (debug).

Measured later the same day (7.12.16): what reads all time. Rule conflicts
3–4 ms; the Uncategorized list (and the history search, which reads the same)
37 ms as recorded, 740 ms grown to a year.
