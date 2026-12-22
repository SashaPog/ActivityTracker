# App

Window, dashboard, settings, tray, autostart. Part of the [specification](../SPEC.md).

## 9. UI

The overlay is in §9.10 (`overlay.md`), live time in §9.9 (`stats.md`), the planned screens for reports, categories and privacy in §9.4–9.6.

### 9.1 Shell

- **Tauri window:** 1100 × 720 default, min 800 × 560; dark theme; a light theme following the system setting is planned.
- **Visual design:** `docs/DESIGN.md` (tokens in `app/src/styles/tokens.css`); every UI task uses its tokens.
- **Design and calm mode** (planned, DS.2; approved by the owner, Dec 22; mockups `docs/design/ds1/`): `ui.layout` chooses the layout, **Classic** (one flow: the day strip, then the blocks side by side) or **Ledger** (the day stands still on the left, the numbers scroll on the right). **Ledger is the default.** Same look, data, words and settings in both. In Ledger the header and the left column stand still and only the right column scrolls; below about 900 px the page is one column, with the numbers first and the day below them. From 1600 px on the sections stand side by side and the Now bar moves into the header, in both designs (table "Window sizes" in `docs/DESIGN.md`). The left column is, by screen: the day as a rail (hours, states, background, a note per stretch; stretches under 30 min join the one before; a click opens what it held), the days of a longer range, the weeks of Reports, the categories, the parts of Privacy. `ui.calm` (default on) hides extras only, never a time that is not shown elsewhere on the page: the donut of categories (its list stays) and short explanations.
- **How to read this page** (planned, DS.2): three short hints on top of the dashboard until "Got it"; Settings → General shows them again.
- **Close button** hides to the tray: the window is destroyed and the tray stays. Quit is in the tray menu only.
- **Left nav:** Dashboard, Settings; Timeline, Reports, Categories and Privacy are planned and shown greyed out.
- **Top bar:** range picker (Day / Week / Month, with ◀ ▶ and "Today"; weeks run Monday–Sunday; ▶ and "Today" are disabled on the range containing today; switching Day/Week/Month keeps the selected day; planned (P.5): a click on the date opens a calendar to pick a day, week or month directly, and a fourth range **Custom** (owner, Dec 22) takes any first and last day: two clicks in the calendar, or "Last 7 / 14 / 30 days"; ◀ ▶ move it by its own length and it never ends after today; when `day_start_hour` is not 0, a muted "day starts at 04:00" note sits next to the date under the header title so that 02:00 belonging to the previous day does not look like a bug), detail-level switch (Compact · Intermediate · Detailed).
- **Tracking status box** at the bottom of the left nav (per the mockup): a dot and "Tracking" / "AFK" (live state) / "Paused · 12 min left" / "Paused until resumed" (private mode: planned), and a "Resume" button while paused, else a split button: "Pause 15 min" on click, and a small menu with 30 min / 1 h / until resumed (the tray's lengths). The menu opens upwards and closes on a click outside or Escape.
- Time format "3 h 20 min"; under 1 min "45 s". **Seconds** (Settings → General → "Show seconds", `dashboard.show_seconds`, default on): every duration on the dashboard shows seconds ("54 min 12 s"), in every range and every row (summary, blocks, top sites, Detailed lists); live ones tick every second. Off: whole minutes everywhere (under 1 min still "45 s"). The overlay and the popup have their own switches. Shown parts are rounded so they add up to the shown total. Planned with the new look (DS.2): default off for a new install, and the main number of the summary always shows its seconds; a choice already saved stays.

### 9.2 Display modes (Dashboard)

Blocks: **Browser**, **Games**, **Apps**, plus summary cards (Active/Passive/AFK, Category shares, Day strip).

| Level | Content |
| --- | --- |
| Compact (default) | **Blocks:** one big number each: used time for Browser and Apps (the Browser block also lists its top 4 sites with bars scaled to the largest and "+ N more sites"; stored time plus live time per site: the row of the site in front ticks, the others stay still); for Games, played (active) time labelled "played", with "open 4 h" beside it (planned: configurable). **Summary cards:** a donut of category shares in % (planned), an active / passive / AFK bar, one day strip colored by state, with desktop time in its own grey and hatched "no data" stretches (the tracker not running; the rest of today stays plain) (day range only; week, and a custom range of up to 7 days, shows one mini strip per day; longer ranges show none). The strip is smoothed for display (gaps under 60 s closed, bars under 1 min absorbed by a touching neighbour); hovering anywhere shows the exact bar nearest the cursor or the no-data stretch, in a tooltip above the strip, or below it when there is no room above (the legend). "Whole day / Active hours" on the timeline card: Active hours fits the strip to the first to last tracked minute (any bar but away, pending included), padded 15 min and rounded out to whole hours from the day start; the week fits all seven strips to one shared span; a day without tracked time keeps the whole day. Hour labels follow the shown span (every 1 / 2 / 3 / 4 h for spans up to 6 / 12 / 18 / 24 h). The choice is kept in the dashboard's local storage (`ui.strip_fit`) (planned: in the settings, with its default). Computed in the UI from the `stats_strips` bars (display only, no stats). |
| Intermediate (planned) | each block shows its top 5 (sites, games, apps) with bars. No tabs, sessions or titles. |
| Detailed | *Today:* plain lists with bars for the selected range, sorted by used time, top 20 per level with "show more" (20 more each time): **Browser** → sites, each expandable to its pages/videos (title + time; one row per URL, named by the title it had longest; "No site data" expands to window titles); **Apps** → apps, each expandable to window titles (title + time); **Games** → games with played / AFK. The summary and the timeline come first, then the three blocks one per row (number on top, list below). The lists show stored time up to `settled_ms` plus live time: only the site in front and, when open, its page in front gain time every second; other rows stay still. Seconds follow the dashboard setting (§9.1). *Full version (planned):* **Browser:** sites, expandable to pages/videos (titles). **Games:** sessions with open/played/passive/AFK. **Apps:** apps expandable to window titles. **Plus:** a minute-level timeline, focus sessions, switching between apps and when you use the PC (hour × weekday), all three for the selected range and each with a sentence that says what it shows (below), and a state filter (Active / Passive / AFK) for the lists (7.5). |

- **Focus, switching and heatmap cards** (planned, 7.5; owner, Dec 22): they follow the selected range (§8). *A day:* the list of its focus sessions, and switches per hour; no heatmap, since the day strip already shows it. *Longer ranges:* number, average and longest of the focus sessions, sessions per day and the longest three; switches in total, per hour of use and per day; the heatmap as the average over the range's days with data. Titles in plain words: "Focus sessions", "Switching between apps", "When you use the PC".
- **Background card**: "In the background · Not counted in used time" with the totals "Watching" (`bg_watch`) and "Listening" (`bg_audio`) of the range, last on the page at every level; hidden while both are 0. The two may cover the same time, so there is no sum. Updated every second like the other totals, also while time is pending. Planned (owner, Dec 22): in Detailed only, under the totals, **what played**. *A day:* one row per stretch in the order it played: start – end ("now" for the one playing), site or app, title, Watching or Listening, length. *Longer ranges:* one row per site or app and kind, the longest first, with the number of days. Six rows, then "+ N more". Aliases and Private time show as everywhere.
- **Now highlight** (mockup `design/design-now-highlight.html`): on Today's day view the row of what is in front (site, page, app, game, alias or "Private time") is highlighted in the Browser block's top sites and in the Detailed lists; in Detailed both the parent (youtube.com) and the current child (its video) are marked (window titles have no live identity, so an app's child is not). Rust names the row in `live.now.row` / `now.page`, so the highlight does not blink at the 10 s saves. Nothing on desktop or away, or on other days and ranges.
- **With the new look** (planned, DS.2; owner, Dec 22): in Compact every block lists its top 3 with "+ N more" (instead of Browser's 4 only). The summary is a table of the states (what it means, bar, time, %) with "Most of it: <app>, 5 h 5 min" above it. The Now bar names on the right what plays in the background; the pending note goes. Order in Ledger: summary, Now bar, Browser, Apps, Games, categories, background; in Classic: Now bar, summary beside categories, day strip, the three blocks side by side, background.
- Planned: in Compact, clicking a block expands **only that block** one level (Compact → Intermediate → Detailed). The expansion is session-only.
- **Per-block levels** (planned): each block has a "⋯ → Always show as …" menu that stores `ui.block_levels[block]`. The global switch sets the default for blocks without an override.
- **PIN** (planned): if `pin.detailed_requires_pin`, any switch to Detailed (global or block) prompts for the PIN unless the session is unlocked.
- Alias and private segments render as their alias name or "Private time" at every level. In Detailed, alias entries cannot be expanded (nothing is stored below them).

### 9.3 Timeline screen (planned)

- **Views** (owner, Dec 22): *Strips* (below) and *As a list* in both designs; Ledger opens with the *Day book*: a row per stretch in Morning, Afternoon and Evening, each part with its total, longer stretches taller, grouped by category, app and site, or every window; a stretch counts where it starts. A click opens the same side panel as in the strips.
- Day view: one horizontal strip per layer.
  - **Main strip:** colored by category, with AFK hatched grey, passive in a lighter tint and away as a gap with a label.
  - **Background strip:** thinner, below the main strip.
- Zoom from the whole day to 5 min (wheel / pinch, around the cursor); a minute grid at high zoom. Also: presets (whole day / active hours / 6 h / 1 h); dragging pans the view, as on a map, and so does Shift + wheel; Shift + drag marks a range and zooms into it (owner, Dec 19). A click without a drag opens the side panel; nothing is selected for editing. Display smoothing scales with the zoom: zoomed in, bars get finer down to the exact segments.
- Hovering a segment shows a tooltip: app/alias, title, URL, state, duration.
- **Clicking a segment** opens a side panel (there are no manual category fixes, §5.3.4, so ranges are not selected):
  - "create a rule from this": prefills the category rule dialog (§9.5), with the category that rule would change in hours;
  - "hide this": opens the privacy rule dialog.

### 9.7 Settings screen

Sub-sections in a list on the left of the page, one page each; the first is open by default:

- **General:** "Start with Windows" (prod only; dev shows a note instead); "Show seconds" for the dashboard (default on); planned: **Look** (design and calm mode, §9.1; the theme); the day start hour (`day_start_hour`, which also starts the week, §9.4) and "Notify when the weekly report is ready" (`report.notify`, 7.7).
- **Overlay** (§9.10): the enable switch, shown now, hotkey (with the "held by another app" warning), layout, widgets (on, items, order or corner), position and Move, session rule (restart on switch / keep for N min), show seconds, opacity, auto-hide; the exclusive-fullscreen note.
- **Tracking:** AFK thresholds for apps, browsers and games (seconds, saved on Enter or when the field loses the focus). **Apps** card: a searchable list of all seen apps, most used in the last 30 days first, 20 at a time, each with its kind ("Automatic (Game)" or set by hand), AFK threshold (empty = the default, shown as the placeholder), passive policy ("Default (…)" or its own) and "Reset". "Passive limit" (`afk.passive_cap_h`, 1–24 h, default 3, §4.2). **Browser extension** card (mockup `design/design-p4-settings.html`, refreshed every 2 s): one row per known browser (Chrome, Edge, Brave, Vivaldi, Opera, Chromium) with *Connected* (a message within 60 s; keepalives come every 20 s), *No messages* (connected but silent longer) or *Not connected* (the app cannot tell "not installed" from "browser closed"), with last message age and extension version, or whether the host key is registered; this flavour's extension ID; "Re-register native host" (and the last registration error); short Chrome install steps with the bundled `browser-extension` folder path when known; "Firefox is not supported yet". "Show seconds in the popup" (`popup.show_seconds`): the popup's site and today times tick with seconds while it is open (it asks every second); the change reaches an open popup at once.
- **Modules** (R.15.2): one switch per module (§1.2), working at once. A module that can't run shows why, such as "needs Sound", and its own choice is kept. The page lists the modules that have a switch: Browser, Video, Sound, Microphone, Fullscreen, Gamepad and Background layers (R.15.3, R.15.5, R.15.6); the overlay keeps its switch on its own page. Background layers need Sound: without it nothing is recorded beside the window in front. The choices are the settings `modules.<id>` (default on, so an upgrade leaves everything on that was on).
- **Data:** DB location and size (`data_info`).
- **About**: version, the app's license (MIT) and "Show licenses": the text of `THIRD-PARTY-NOTICES.txt` (§10.1), loaded on demand.

### 9.8 Tray

- **Icon:** normal while tracking, grey with a pause badge while paused. Planned: private, AFK.
- **Tooltip:** "Today: 5 h 12 min used · now: <app or alias or Private time>". Uses the privacy-filtered live sample. Refreshed when the pointer enters the icon (no timer), from stored time up to the settled point plus the live overlay (incl. pending); "now" is Desktop or Away when nothing is in front.
- **Left click** opens the dashboard; the menu is on right click. Resume is enabled only while paused; picking a Pause length while paused changes how long.
- **Menu:**
  - Open dashboard
  - Show widget (planned)
  - Pause ▸ 15 min / 30 min / 1 h / until resumed
  - Resume
  - Private mode (toggle, planned)
  - Hide current app (planned)
  - Quit
- **Widget** (planned): a small frameless always-on-top window (320 × 220) near the tray, showing the Compact view of today. It closes on blur and is destroyed on close.

### 9.11 Autostart

`tauri-plugin-autostart` (HKCU Run key), started with `--minimized` so the dashboard does not open. **Prod only:** dev never registers the plugin, its commands refuse, and Settings shows a note instead of the toggle. The HKCU Run key (value named after the product) is the only record: no setting is stored. **On by default for new installs**: the first start, when there is no database yet, turns it on; with a database (an upgrade, or a reinstall that kept the data) it is never changed. The dashboard window has `create: false` in the config; setup opens it unless the app started with `--minimized`, and a second launch with `--minimized` opens nothing. Commands: `autostart_get` (`{available, enabled}`), `autostart_set(on)`.
