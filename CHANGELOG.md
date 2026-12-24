# Changelog

One entry per release (SPEC §10.1). Versions are `0.<phase>.<n>`.

## 0.5.4 (2026-12-24)

Overlay fixes.

After the update: click reload (↻) on "Activity Tracker" in
`chrome://extensions`, in each Chrome profile. Your data stays as it is.

- No window title bar shows when you drag a panel in the separate layout.
- When a monitor is disconnected or connected, the overlay moves to where it
  belongs by itself.

## 0.5.3 (2026-12-24)

Fixes.

After the update: click reload (↻) on "Activity Tracker" in
`chrome://extensions`, in each Chrome profile. Your data stays as it is.

- Starting the app while it is paused "until resumed" no longer fills the
  dashboard with errors.
- Setting the clock ahead by mistake and back no longer stops recording until
  the time catches up.
- Overlay: no window title bar shows around the panels, and a panel follows
  when its monitor is disconnected.

## 0.5.2 (2026-12-23)

Parts of the app can be switched off.

After the update: click reload (↻) on "Activity Tracker" in
`chrome://extensions`, in each Chrome profile. Your data stays as it is.

- Settings → Modules: Browser, Video, Sound, Microphone, Fullscreen, Gamepad
  and Background layers can each be switched off while the app runs. What is
  off is not watched at all; time already recorded stays and is still shown.
  Everything that was on stays on after the update.
- With the Browser module off, the extension shows "Switched off".
- Keyboard: the pause menu works with the arrow keys, and the day strip shows
  its details with Tab and the arrow keys.
- Grey text such as "away" and "desktop" is easier to read.
- The dashboard redraws only what changed each second.
- Overlay: in Move mode the frame leaves room around the panels.
- "Start with Windows" stays on when you update. Updating used to switch it
  off.
- On the night the clocks go back, a day now starts when the clock really
  shows your start hour (in some time zones an hour later than before).

## 0.5.1 (2026-12-13)

After the update: click reload (↻) on "Activity Tracker" in
`chrome://extensions`, in each Chrome profile. The database is backed up and
then converted, so 0.5.0 can't open it any more; the way back is the backup
(`docs/RELEASE.md`, "Restore a backup").

- Privacy: a browser window's title is only stored once the extension confirms
  which tab it shows. An incognito title could be stored for a moment before.
  Without the extension, browser time has no titles any more.
- If the database can't be opened (damaged, or from a newer version), the app
  says so and what to do, instead of disappearing.
- Days from long ago open as fast as today in the dashboard.
- The windows and the tray keep reacting while a long range loads.
- An old backup that can't be deleted no longer stops the start after an update.
- If the database can't be written at the moment you turn out to be away from
  the keyboard, that time is corrected at the next write. It used to stay Active.
- A changed setting or app rule counts at once. The limits for idle time used to
  take up to 10 seconds.
- Today's time no longer jumps up for a few seconds when a song or video in the
  background changes. Stored time was always right.
- The dashboard and overlay stay fast however long the history gets.
- Settings → About shows the version and the licenses. Activity Tracker is under
  the MIT License.

## 0.5.0 (2026-12-12)

Passive time, background sound and video, and idle settings per app.

**After updating:** open `chrome://extensions` (Edge: `edge://extensions`)
and click reload (↻) on Activity Tracker; Settings → Tracking reminds you
until it is done. The browser now lists "Read and change all your data on all
websites": the extension looks on pages only for whether a video is playing
and tells only the app. Nothing leaves your PC.

- Passive time: without input, time counts as Passive instead of AFK while a
  video plays in a tab you can see (also muted or on another monitor), the app
  in front plays sound or is fullscreen, or the microphone is in use. In games
  only a video or the microphone counts. A paused video is AFK.
- Passive limit: without input for longer than 3 hours (1 to 24 in Settings →
  Tracking) time is AFK even if a video still plays.
- "In the background" on the dashboard: Watching (a video you can see beside
  the window in front) and Listening (music apps, background tabs, covered
  windows). Not part of used time.
- Settings → Tracking: idle thresholds for apps, browsers and games, and for
  each app its kind, threshold and passive rule.
- Gamepad input (XInput) counts as activity.
- New installs start with Windows by default (Settings → General turns it
  off). Updates keep your choice.
- Settings → Tracking explains the extension setup step by step, also for
  Edge, and says when the extension has to be reloaded.
- Fix: the browser connection did not start on PCs without the Visual C++
  runtime.

## 0.4.1 (2026-12-12)

Several Chrome profiles and incognito.

- Several Chrome profiles: install the extension in each profile to see
  its sites. A window no extension reports (a profile without it) is now
  "No site data", not Private time, and its title is not stored.
- Private time only when the extension reports an incognito window: turn
  on "Allow in Incognito" for the extension (its Details page in
  `chrome://extensions`). Incognito URLs and titles never leave the
  browser.
- Switching profiles no longer counts a second or two as Private time.
- Settings → Tracking: number of connected profiles, "Allow in Incognito
  on/off" and an install hint.

## 0.4.0 (2026-12-11)

Browser sites, the Detailed view and live seconds.

- Browser extension (Chromium, Manifest V3) and native host: the app sees
  the active tab's site and page, only on this PC (Native Messaging, no
  network). Incognito tabs count as "Private time"; browser dialogs, the
  extension popup and DevTools do not. Install: see `docs/RELEASE.md`
  (the installer puts the extension in
  `%LOCALAPPDATA%\Activity Tracker\browser-extension\`).
- Browser block: top 4 sites with colored badges and "+ N more"; the site
  in the Now bar ("Google Chrome · youtube.com").
- Extension popup: this site's time today, today's used time, pause state,
  "Tracker not running" when the app is closed; optional seconds.
- Settings → Tracking: per-browser connection status, extension ID and
  folder, "Re-register native host".
- Detailed view (lite): Browser sites → their pages/videos, Apps → window
  titles, Games with played / AFK; 20 rows at a time with "show more".
- Live seconds: the site and page you are on tick on Today; Settings →
  General → "Show seconds" (default on) shows seconds on every dashboard
  time; opening or focusing the window shows unsaved time at once.
- "Now" highlight: the site, page, app or game you are on stands out
  (violet, pulsing NOW pill) on Today.
- Day strip: "Whole day / Active hours".
- Overlay: explicit labels ("Used today", "Chrome · 8 min · AFK 0 s", the
  site line with its badge), Combined layout shows shared rows once, show
  seconds, wider panels that cut names before times; the pill shows the
  site instead of the browser name; compact session clock ("0:22",
  "12:05", "1:02:33").
- Page titles drop notification counters like "(170) ".
- The sidebar stays in place on long pages.

## 0.3.1 (2026-12-11)

The overlay, Settings sections and a fix.

- Overlay (Settings → Overlay, off by default): small always-on-top panels
  over any window. Click-through, never takes focus, no injection into any
  process. Widgets, any combination, each with its own items:
  - A Mini pill: app, session time, AFK in the session;
  - B Card: session time, today's state bar, today used / AFK, and over a
    game its played / AFK today;
  - C Blocks: Browser / Games / Apps today with bars.
  Combined layout (one panel, chosen order, corner or Move) or Separate (one
  panel per widget, each with its own corner or dragged in Move mode,
  positions kept per monitor). Hotkey Ctrl+Shift+O (changeable, with a
  warning if another app holds it), opacity, "only show over games".
  Exclusive fullscreen is not supported: use borderless. Hidden, it costs
  nothing; shown, ~80 MB (one panel) to ~120 MB (three separate panels),
  see `docs/PERF.md`.
- Settings has sections: General, Overlay, Tracking, Data (database
  location and size, version).
- Fix: big numbers never break inside "47 s" and shrink in narrow cards.

## 0.3.0 (2026-12-10)

The first prod release: the daily install, with everything from phase 3.

- Tracking of the focused app with active / AFK / away states, merged into
  segments in a local SQLite database (phases 1–2).
- Compact dashboard: day / week / month, used time with active / passive /
  AFK parts, Browser / Games / Apps blocks, day strip, live seconds on today.
- Tray: open, pause (15 min / 30 min / 1 h / until resumed), resume, quit;
  tooltip with today's used time. Closing the window keeps the app in the
  tray; a second launch focuses the window.
- Pause from the sidebar or the tray; a timed pause resumes by itself.
- Start with Windows (Settings), in the tray without a window.
- App names from the exe's file description.
- Prod and dev flavours with separate data; a database backup before every
  upgrade (the last 5 are kept).
