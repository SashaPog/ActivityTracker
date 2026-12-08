# PC Activity Tracker: Project Idea

Input for the agent: turn this into a detailed technical spec, a `CLAUDE.md` and a task list.

## Goal and core principle

A personal Windows desktop app that automatically tracks where time goes (apps, browser tabs, games) and shows statistics.
The app measures **attention, not open windows**: only what is focused and actively used counts.

- 50 open tabs count for nothing. Only the active tab in the focused browser window counts.
- A game open in the background, or focused with no input, does not count as "played". That is AFK.
- All data stays local. The app is lightweight and must not affect game performance.

## What to track

Trackers send a heartbeat every second; a collector merges identical heartbeats into continuous time segments.

| Source | Data | Purpose |
| --- | --- | --- |
| Active window | process (`chrome.exe`, `cs2.exe`), window title, start/end | basis of all tracking |
| Browser (extension) | active tab URL, domain, title | tell sites apart, not just "Chrome" |
| Keyboard and mouse | time of last input | AFK detection |
| Gamepad | time of last controller input | the OS does not count gamepad as input |
| System events | screen lock, sleep, hibernate, shutdown | "away" state |
| Audio | whether the focused window's process is playing audio | passive watching (video, streams) |
| Fullscreen | whether the window covers the whole monitor | passive watching, games |
| Microphone | whether the mic is in use | a call is activity without input |

## Activity states and AFK

Every segment has one of four states. Stats show them separately, e.g. "game open 4 h, actually played 2.5 h".

| State | Condition |
| --- | --- |
| Active | input (keyboard, mouse, gamepad) in the focused window |
| Passive | no input, but the focused window plays audio, is fullscreen, or a call is running (mic) |
| AFK | no input longer than the threshold and no signs of passive watching |
| Away | screen locked, PC asleep or off |

Rules:

- **Retroactive subtraction.** When the threshold fires, the time from the last input up to that moment also becomes AFK.
- **Per-app thresholds.** Default ~3 min; games shorter (~1 min); browser longer (~5 min, reading). Configurable.
- **Minimized or background games** do not count at all.
- **Multiple monitors.** A video on the second monitor while working on the first is recorded separately as "background watching" and does not override the main activity.
- **Background music** (e.g. Spotify not focused) is a separate layer and does not change the main state.

## Categories and statistics

Categories:

- Rules by process, domain or title keyword: `youtube.com` → Entertainment, `code.exe` → Programming, title contains `Jira` → Work.
- Hierarchy: Games → CS2 / Minecraft, Work → Project X.
- A rating per category: productive, neutral, time-wasting.
- Manual fix: select a segment on the timeline and change its category.

Statistics:

- Day timeline: colored strip with AFK gaps.
- Top apps, sites and games per day, week, month.
- Heatmap by hour and weekday.
- Focus sessions (longest stretch without switching) and context switches per hour.
- Active vs passive vs AFK ratio.
- Trends, comparison with last week, weekly report.

Post-MVP: goals and limits with notifications, focus mode (Pomodoro), history search, project tracking via window title (project name in the editor), Steam and Spotify integrations, CSV/JSON export.

## Privacy

Each site, tab or app can be set to one of three levels. Rules match by single tab, whole domain (`*.reddit.com`) or title keyword.

| Level | Shown as | Stored |
| --- | --- | --- |
| Normal | real name, domain, title | everything |
| Alias | a user-chosen name (`reddit.com` → "Reading") | only alias, category and time; real address only as a salted SHA-256 hash; titles not stored |
| Ignore | nothing, or "Private time" | nothing, except (optionally) duration |

Requirements:

- An alias has its own category so overall stats stay honest.
- Aliases apply everywhere: dashboard, reports, export, notifications, tray tooltips.
- The rule list (what maps to which alias) is protected by a PIN.
- Incognito tabs are not tracked. App blacklist.
- Quick add: "hide this site" button in the browser extension, "hide current app" in the tray.
- Pause tracking for N minutes, or "everything now = Private time" mode.
- Optional: database encryption.
- UI hint to pick neutral aliases ("Project B", not "Secret site").

## Display modes

The dashboard has three detail levels, switched with one button.

| Level | What is visible |
| --- | --- |
| Compact | big blocks: "Browser: 3 h 20 min", "Games: 2 h", category shares in %, active time and AFK, one day strip |
| Intermediate | block + top 5 inside (top sites, top games), no tabs or sessions |
| Detailed | browser → sites → tabs and videos; games → sessions with active and AFK time; apps → windows and titles; minute-level timeline, heatmaps |

- In compact mode, clicking a block expands only that block.
- Detail level can be set per block (e.g. games always detailed, browser always compact).
- Compact is the default; detailed opens after a PIN, if enabled.
- Weekly reports also come in two versions: short and detailed.
- The compact view also works as a tray widget.

## Tech stack and architecture

Stack: **Tauri 2**: core in **Rust**, UI in **TypeScript + React**, data in **SQLite**. Target: Windows.
Rust keeps resource usage low next to games, and its strict compiler catches errors before runtime. The UI and the extension are JS/TS, so the owner can read and edit them.

Data flow:

```
[Window/process tracker] ─┐
[Input + gamepad (AFK)]  ─┤
[Sleep, lock, audio]     ─┼─► Collector (heartbeat → segments) ─► SQLite ─► Analyzer (states, categories, privacy) ─► Dashboard (Tauri + React, tray)
[Browser extension]      ─┘
```

| Task | Solution |
| --- | --- |
| Active window, process, title | Win32: `GetForegroundWindow`, `GetWindowText`, `GetWindowThreadProcessId` (`windows-rs` crate) |
| Idle time | `GetLastInputInfo` |
| Gamepad | XInput, `gilrs` crate |
| Audio per process | Windows Core Audio, per-process audio sessions |
| Fullscreen | compare window rect with monitor rect |
| Lock, sleep | `WTSRegisterSessionNotification`, power events |
| Browser tabs | Manifest V3 extension (JS) → Native Messaging → app |
| Database | SQLite (`rusqlite`), optional SQLCipher encryption |
| Aliases | salted SHA-256 |
| Charts | ECharts or Recharts |
| Tray, autostart | Tauri plugins |

Repo structure: `tracker-core` (Rust: trackers, collector, AFK, privacy), `app` (Tauri + React: dashboard, settings, tray), `browser-extension` (JS).

Inspiration: the open-source ActivityWatch project uses a similar tracker + heartbeat architecture.

## MVP phases and agent requirements

Each phase ends with a working result that can be checked by hand.

1. Active window + idle tracker, segments written to SQLite, minimal output (console or simple page).
2. Heartbeat merging into segments and active / AFK / away states, with unit tests.
3. Dashboard: top apps per day, compact mode, tray icon, autostart.
4. Browser extension (active tab) via Native Messaging.
5. Passive state (audio, fullscreen, mic), gamepad, per-app AFK thresholds.
6. Privacy: ignore, aliases with hashes, PIN.
7. Categories, timeline, detailed and intermediate modes, weekly report.
8. Post-MVP: goals and limits, focus mode, search, integrations, export.

Agent requirements:

- First, write a detailed technical spec and a `CLAUDE.md` for the project based on this document.
- Work in small phases, one at a time; run the build and tests after each.
- Cover segment merging, AFK and privacy logic with tests.
- Keep the app lightweight: target under ~50 MB RAM and near-zero CPU.
- Send nothing over the network: all data stays local.
- Open question: Windows only, or also Linux/macOS? (Assume Windows only unless told otherwise.)
