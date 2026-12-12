# Changelog

One entry per release (SPEC §10.1). Versions are `0.<phase>.<n>`.

## Unreleased

- New installs start with Windows by default (Settings → General turns it
  off). Updates keep your choice.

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
