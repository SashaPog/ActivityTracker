# Performance measurements

Budget (SPEC §0): < 50 MB RAM for the app process with the dashboard and
the overlay closed, < 0.5 % average CPU of one core.
Memory is the private working set (Task Manager's "Memory" column) of the
app process and every WebView2 process under it.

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

**Overlay**, ten one-second ticks between two writes:

| Data | Before | Index | Index and kept totals |
| --- | --- | --- | --- |
| 5 days | 15.5 ms | 10.2 ms | 1.2 ms |
| 1 year | 1,360 ms | 10.0 ms | 1.4 ms |

So with a year of history the overlay's queries take 0.14 ms per second on
average instead of 136 ms. The overlay keeps its stored totals and queries
them again when the settled point moves (SPEC §9.10).
