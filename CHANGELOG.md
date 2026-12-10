# Changelog

One entry per release (SPEC §10.1). Versions are `0.<phase>.<n>`.

## Unreleased

- Overlay (Settings → Overlay, off by default): a small always-on-top panel
  over any window with the app in front and its time, today's used / active /
  AFK and, over a game, its played / AFK today. Click-through, never takes
  focus; hotkey Ctrl+Shift+O (changeable), corner presets or Move to place it
  anywhere, opacity, "only show over games". Exclusive fullscreen is not
  supported: use borderless.
- Overlay widgets: A Mini pill, B Card, C Blocks, any combination, each with
  its own items; Combined (one panel, chosen order) or Separate (one panel
  per widget, each placed and moved on its own).
- Settings has sections: General, Overlay, Tracking, Data (database location
  and size).
- Big numbers never break inside "47 s" and shrink in narrow cards.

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
