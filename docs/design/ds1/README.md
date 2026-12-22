# DS.1: the design of the whole app

**Approved by the owner on Dec 22, 2026:** both designs stay as they are and the user can choose; **Ledger with the calm mode on is the default**; there is no third version. The rules are in `docs/DESIGN.md` ("The new look") and SPEC §9.1–9.3; tasks DS.2, 6.*, 7.* and P.* build it. Where this prototype and those documents differ, the documents win.

## How to open

Open `index.html` in Chrome or Edge (offline, no server needed). The fonts come from `app/node_modules` after `pnpm install`; where the browser refuses fonts from `file://`, the pages fall back to Segoe UI. With a server they always load, for example `python -m http.server` in the repository root, then `http://localhost:8000/docs/design/ds1/` (this simple server sometimes drops a file; if a page looks unstyled, reload it).

The black bar on top is not part of the app. It switches the theme, the empty database, the Categories module, whether a PIN is set (the prototype's PIN is `1234`) and seconds. On the right it opens what lives outside the window: the overlay over a game, and the tray with its menu and widget. Choices are kept in the browser's local storage.

## The data

`shared/` is the same for every version: one invented Saturday (Dec 19, 2026, "now" 21:47, the day starts at 04:00) with VS Code, Chrome (GitHub, docs.rs, YouTube), Telegram and Discord, two away breaks, an alias ("Reading"), Hidden time ("Notes"), an ignored site with its time kept, incognito, and Aion 2 from 19:05 with music from a YouTube tab in the background; Spotify, YouTube Music and a talk played behind other windows earlier. The other days since Nov 30 are generated from a seed. Every number on every screen comes from these segments through one set of functions, so all totals agree, and live numbers tick every second.

## One look, two designs, a calm mode

Owner, Dec 22: the calm look becomes the base of both designs, design 1 or 2 can be chosen, and the calm mode can be switched off.

- **One look:** font, weights, background, lines, hover, buttons and rows are the same in both designs. One strong number per screen, names and times in regular weight, thin grey row bars, frames only under the mouse. Site letters keep their color and sections their icons. The letters stand in for real pictures: site icons are task 8.12, app icons have no task yet.
- **The design** (Settings → General → Look, or the bar on top): **Classic** is one flow (the day as a strip, then Browser, Games and Apps side by side), **Ledger** keeps the day still on the left. Both have the same data, words, screens and settings. In this prototype each design is a page and a choice opens the other one at the same screen; in the app it is a setting.
- **The calm mode** (same place, on by default) only takes information away: the donut of categories (its list stays), what each state means, the explanations under Browser and Apps, and the lines between Ledger's rail and its notes. Off, all of it is back.
- **Files:** `v1/` holds what both share: `look.css` (sizes and components), `panes.css` (colors, lines, hover), `voice.css` (weights), `calm.css` (what the calm mode hides), `design.js` (the choice), `guide.js`, `behind.js`; only `classic.css` is Classic's own. `v2/` holds Ledger's layout. The louder looks from before are only in git (`6bb10d2`).

Classic got what was agreed for Ledger: panes and lines instead of cards, a header that stands still, the summary with "Most of it: …", the background in the Now bar and its list in Detailed, the top three in every block, "How to read this page", seconds only on the main number.

Checked in headless Chrome, both designs with the calm mode on and off, at 1280 and 1000 px: every screen, range and level (152 per run), both themes, the empty database, categories on and off: no errors, nothing wider than the window, text contrast on plain backgrounds at least 4.5:1. At 800 px, the smallest window, the same with the calm mode on: Ledger shows the numbers first and the day below them. **Window sizes (owner, Dec 22):** wide windows left the right side and the header empty, since sections had a fixed largest width. Now they use the room (`v1/wide.css`, table in `docs/DESIGN.md`). Checked again in both designs at 800, 1100, 1366, 1600, 1840 and 2560 px without the calm mode. The choice of design keeps the screen, level, theme and calm mode.

Open point: two designs in the real app mean two dashboard layouts to build and test for every later change of the dashboard; the look, the data and most screens are shared.

## Version 1 · Classic (`v1/`)

Today's app, finished as the documents describe it, in the shared look. It loads the app's own `tokens.css`; `v1/theme.css` adds only what is new:

- **Light theme (P.2):** a second set of values for the same tokens.
- **Productivity colors** `--level-0…4` (Focus work green … Distracting red) and **category colors** `--cat-1…11` (the user picks one per category), both themes.

Screens: Dashboard (Compact, Intermediate, Detailed; the state filter of 7.5; focus sessions, switching between apps and "When you use the PC" for the selected range, game sessions; per-block "Always show as" and click-to-expand; the Now bar and Now highlight; the background card), the date picker (P.5) with the range Custom, Timeline (zoom with the wheel, drag to pan, Shift+drag to zoom into a range, presets, colors by category or state, the side panel with "Create a rule" and "Hide this", and "the day as a list"), Weekly report (short and detailed, deltas, older weeks), Categories (Overview: cards, what is inside and why; Edit: tree with drag, colors and default productivity, rules with the test box and "Move this rule up", Uncategorized with multi-assign, the rule dialog with the search in the history, the preview in hours and Undo, delete with "where does the time go"), Privacy (locked and unlocked, rules with the test box, aliases, apps never recorded, incognito, PIN set/change/remove/reset, private mode, threat model, the add-rule dialog with the neutral-name warning), Settings (General, Overlay, Tracking, Modules, Data, About, with search and "reset to defaults"), the overlay with widgets A–D, Combined/Separate, corner, opacity and Move mode, the tray tooltip, menu, icon states, widget and the "report ready" notification, and the empty database with the extension setup.

### Review before the owner sees it

Done by hand in the browser (dark, light, empty database, 1280 × 860): no console errors; every screen renders; totals agree between the summary, blocks, report, overlay and tray. Not done with the Design plugin's critique and accessibility skills this time.

**Owner's round (Dec 22):** the timeline tooltip stayed on the screen (fixed); the three statistics cards were unclear and the same in every range; a period with a first and a last day; Categories split into Overview and Edit; the search in the rule dialogs. Checked in headless Chrome at 1280 px wide: every screen in every range and level renders without errors; the search, a pick, moving an app, Custom and the tooltip were tried.

Open points:
- **Hover-only details:** strip and timeline tooltips need a keyboard way in the real build.
- **Color alone:** the timeline marks AFK by hatching and passive by a lighter tint; the dashboard strip still uses color only.
- **Hidden time unlocked:** with the PIN entered, Obsidian shows its real name, so the alias "Notes" reads 0 s this week on the privacy page.
- **The tray widget** is drawn open; in the app it opens on a click and closes on blur.

## Version 2 · Ledger (`v2/`)

The owner's choice (Dec 22): the variant "B · Ledger" of the first round, as a full site and easier to read. It has every screen of version 1 with the same data and behaviour: it loads version 1's scripts and styles and changes the layout on top (`ledger.css`, `book.css`, `scroll.css`, `rail.js`, `book.js`, `ledger.js`, `scroll.js`).

- **The rail** is the left column of the screens about time. A day: its hours from top to bottom with states, background sound, and a note per stretch (names, start and end, length); a click opens what the stretch held. A week, month or Custom: its days, a click opens the day. Reports: the weeks. Categories: the categories. Privacy: the parts of the page.
- **The header and the left column stand still** (owner, Dec 22); only the right column scrolls, also with the wheel over the left one. The rail takes the height of the window. Windows under about 900 px wide (1080 px for Categories and Privacy, 1120 px for the timeline) scroll as one page.
- **Panes and lines, after the Claude app** (owner, Dec 22; replaces the IntelliJ islands): the menu, the left pane and the sections touch, parted by a clear 1 px line and a different background; the sections share one tone. No lines inside a section. Neutral greys; blue is for data and links, the main button is near white (near black in the light theme).
- **Everything under the mouse lights up:** rows, table rows, buttons, tabs, menu items, notes on the rail, links; what is chosen stays lit, one step stronger. Buttons and switches have round corners (10 px), rows 8 px. All of it is in `v1/panes.css`.
- Each section has its name on the left and one strong number on the right; the summary is a table of states with what each state means in plain words.
- **The timeline opens as a day book:** a row per stretch, longer ones taller, in the parts Morning, Afternoon and Evening with their totals (a stretch counts where it starts), grouped by category, app and site, or every window. "Strips" (zoom and pan) and "As a list" stay.
- **Easier to read than round 1:** text 16 px instead of 14, the smallest 13 instead of 11; stronger grey text; the main number is the only one with seconds by default; AFK is hatched on the rail; buttons are at least 24 px.

Checked in headless Chrome at 1280 and 1000 px, again after the panes, hover with a real pointer: every screen, range and level, both themes, the empty database, categories on and off, without errors; text contrast on plain backgrounds is at least 4.5:1. **Owner's round (Dec 22):** the design and the theme are "super"; asked for lighter, the needed information at once, clear edges of sections, and a page that does not overwhelm a newcomer. So: sections got surfaces instead of rules, then the look of IntelliJ's islands, then panes as in the Claude app; the summary says "Most of it: …"; the rail names fewer stretches, with the length only (the times are in the tooltip and after a click); every block shows its top three in Compact; "How to read this page" shows until "Got it" and opens again from the rail; the day start and the pending note are hidden. The Now bar names what plays in the background, and the background section is last on the page at every level, as SPEC §9.2 says (the owner missed both); in Detailed it also lists what played (`v1/behind.js`, `v1/behind.css`).

The checks also found three faults of version 1, fixed in it: the day bars of the report were cut to nearly one height, the overlay and tray failed on an empty database, and the green and red text of the light theme was too pale.

Open points:
- Every block shows its top three in Compact; `docs/spec/app.md` has rows only for Browser (four). The spec now says so too (§9.2).
- Between two breaks a day can have many short stretches; those under 30 minutes join the one before them on the rail (the day book shows all).
- The setting "Fit the day strip to active hours" is not shown: the rail always fits them.
- At 1000 px the rail's notes are cut; the names stay whole from about 1120 px.
- The empty database still uses version 1's strip, not an empty rail.

## No version 3

The owner dropped it on Dec 22. Before Ledger, the owner turned down "the day as a timetable" and looked at six directions in `directions/` (one full-screen sketch each; the menus in them do nothing). They stay as a record only.
