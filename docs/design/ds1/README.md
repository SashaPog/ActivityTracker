# DS.1: three designs of the whole app

The owner picks one of three complete designs (or parts of several); the chosen one goes into `docs/DESIGN.md` and SPEC §9, and the UI tasks point at it.

## How to open

Open `index.html` in Chrome or Edge (offline, no server needed). The fonts come from `app/node_modules` after `pnpm install`; where the browser refuses fonts from `file://`, the pages fall back to Segoe UI. With a server they always load, for example `python -m http.server` in the repository root, then `http://localhost:8000/docs/design/ds1/`.

The black bar on top is not part of the app. It switches the theme, the empty database, the Categories module, whether a PIN is set (the prototype's PIN is `1234`) and seconds. On the right it opens what lives outside the window: the overlay over a game, and the tray with its menu and widget. Choices are kept in the browser's local storage.

## The data

`shared/` is the same for every version: one invented Saturday (Dec 19, 2026, "now" 21:47, the day starts at 04:00) with VS Code, Chrome (GitHub, docs.rs, YouTube), Telegram and Discord, two away breaks, an alias ("Reading"), Hidden time ("Notes"), an ignored site with its time kept, incognito, and Aion 2 from 19:05 with music from a YouTube tab in the background. The other days since Nov 30 are generated from a seed. Every number on every screen comes from these segments through one set of functions, so all totals agree, and live numbers tick every second.

## Version 1 · Classic (`v1/`)

Today's app, finished as the documents describe it. It loads the app's own `tokens.css`; `v1/theme.css` adds only what is new:

- **Light theme (P.2):** a second set of values for the same tokens.
- **Productivity colors** `--level-0…4` (Focus work green … Distracting red) and **category colors** `--cat-1…11` (the user picks one per category), both themes.

Screens: Dashboard (Compact, Intermediate, Detailed; the state filter of 7.5; focus sessions, switching between apps and "When you use the PC" for the selected range, game sessions; per-block "Always show as" and click-to-expand; the Now bar and Now highlight; the background card), the date picker (P.5) with the range Custom, Timeline (zoom with the wheel, drag to pan, Shift+drag to zoom into a range, presets, colors by category or state, the side panel with "Create a rule" and "Hide this", and "the day as a list"), Weekly report (short and detailed, deltas, older weeks), Categories (Overview: cards, what is inside and why; Edit: tree with drag, colors and default productivity, rules with the test box and "Move this rule up", Uncategorized with multi-assign, the rule dialog with the search in the history, the preview in hours and Undo, delete with "where does the time go"), Privacy (locked and unlocked, rules with the test box, aliases, apps never recorded, incognito, PIN set/change/remove/reset, private mode, threat model, the add-rule dialog with the neutral-name warning), Settings (General, Overlay, Tracking, Modules, Data, About, with search and "reset to defaults"), the overlay with widgets A–D, Combined/Separate, corner, opacity and Move mode, the tray tooltip, menu, icon states, widget and the "report ready" notification, and the empty database with the extension setup.

### Review before the owner sees it

Done by hand in the browser (dark, light, empty database, 1280 × 860): no console errors; every screen renders; totals agree between the summary, blocks, report, overlay and tray. Not done with the Design plugin's critique and accessibility skills this time.

**Owner's round (Dec 22):** the timeline tooltip stayed on the screen (fixed); the three statistics cards were unclear and the same in every range; a period with a first and a last day; Categories split into Overview and Edit; the search in the rule dialogs. Checked in headless Chrome at 1280 px wide: every screen in every range and level renders without errors; the search, a pick, moving an app, Custom and the tooltip were tried.

Open points:
- **Seconds everywhere** ("9 h 41 min 20 s" in every row) is busy; seconds could tick only on live rows.
- **Hover-only details:** strip and timeline tooltips need a keyboard way in the real build.
- **Color alone:** the timeline marks AFK by hatching and passive by a lighter tint; the dashboard strip still uses color only.
- **Hidden time unlocked:** with the PIN entered, Obsidian shows its real name, so the alias "Notes" reads 0 s this week on the privacy page.
- **The tray widget** is drawn open; in the app it opens on a click and closes on blur.

## Versions 2 and 3

Version 1 was accepted on Dec 22. For version 2 the owner turned down "the day as a timetable" (a vertical column of named blocks) and asked for more directions: `directions/` shows six, each as one full-screen sketch of the main screen with the same data (Map, Dial, Worktable, Story, Library, Metro). The menus in them do nothing; the chosen one becomes version 2 with every screen.
