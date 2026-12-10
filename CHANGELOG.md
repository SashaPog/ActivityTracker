# Changelog

One entry per release (SPEC §10.1). Versions are `0.<phase>.<n>`.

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
