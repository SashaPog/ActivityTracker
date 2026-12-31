# Design system

The UI's visual rules. **Every UI task uses these tokens**: the CSS variables in `app/src/styles/tokens.css`. Do not put raw colors, radii or font stacks anywhere else. When a new value is needed, add a token here and in `tokens.css` in the same change.

The main window wears the look approved in the DS.1 prototype (`docs/design/ds1/`, task DS.2); the parts not built yet are marked. The overlay and the extension popup keep the earlier look.

Mockups (`docs/design/`): `design-compact.html` and `design-detailed.html` (dashboard, phase 3 / 7), `design-overlay.html` (overlay widgets, §9.10), `design-p4-dashboard.html`, `design-p4-popup.html` and `design-p4-settings.html` (phase 4: Browser block with top sites, Now bar site, popup, Settings → Tracking; only the parts marked "NEW" changed, numbers and IDs are placeholders), `design-now-highlight.html` (task 4.10.4: the "Now" highlight of the row in front). They come from another design tool. Read them for the visual design only; ignore `<x-dc>`, `<sc-for>`, `{{...}}` and the script block. They load Google Fonts; the app must not (no network, CLAUDE.md), so the fonts are bundled (see Type).

## The look (approved Dec 22, 2026)

The rules of the main window. `docs/design/ds1/` shows them as a clickable prototype (`index.html`; `README.md` has the reasons); where the two differ, this file wins.

**Principles.** A newcomer finds the needed number at once and is not overwhelmed. One strong number per screen; everything else is quiet. Color means something: a state, a category, a site, a link, the row in front.

**Two layouts, one look.** *Classic* (default) and *Ledger* differ only in where things stand (SPEC §9.1). Colors, type, rows, words and settings are the same, so a component is written once. *Calm mode* (default off) only hides extras; it never changes a style.

**Panes and lines, not cards.** The menu, the header, the left pane and the sections touch. A 1px `--border` line and a different background part them; no shadows, no gaps, no radius. Inside a section there are no lines. Section padding 26px above, 28px below, 24px at the sides.

**Type.** The same two fonts. Main number 60px/600; page title 26px/600; section title 17px/500 display; section number 20px/500 display in `--text-secondary`; rows and labels 15px/400; body 16px; fine print 13px, nothing smaller except the NOW word (11px). Names and times in rows are regular weight.

**Rows.** A 24px tile (sites: white letter on `--site-1..10`; apps: grey letter; private: lock), the name, the time on the right, a 3px `--track-strong` bar below without a track. Section titles keep their icon. In Detailed a row that opens has a 20px arrow before the tile; its parts sit behind a 1px `--border` line.

**Under the mouse** everything clickable and every row gets `--hover`; what is chosen stays lit. Buttons and segmented controls have a 10px radius and no frame until the mouse is over them (fields one types in keep it); rows 8px. Keyboard focus keeps the `--accent` ring.

**What happens now.** The Now bar: dot, "Now", the app, the state as a plain word, the time; on the right what plays in the background, with an icon. The row in front: name and time in `--now-text`, bar in `--now`, the word NOW with a pulsing dot (still with the animations off); no tint, stripe or glow.

**Loading and empty.** Plates (`shell/Loading.tsx`) stand where numbers and rows will, in `--track`, breathing to `--raised`; the title is there at once. Nothing to show is said in one line and, for the current range, a hint (`shell/Empty.tsx`); a whole screen gets an icon, a title and what to do. Never a row of zeros.

**Motion.** Only to follow a change: width, height and the ring 0.35 s ease-out (`styles/motion.css`), the big number counts to a far value. Nothing slides or fades in. With `:root[data-still]` (the setting `ui.motion`) nothing moves; every new animation needs its rule there.

**States in plain words.** "you typed or used the mouse", "a video or a call, hands off", "left open, nobody there". AFK is hatched on Ledger's rail and on the timeline, so color is not the only sign.

**Window sizes** *(owner, Dec 22: no unused space in a wide window)*. Width of the window, not of the screen; the smallest is 800, a new window is 1100.

| Width | Ledger | Classic |
| --- | --- | --- |
| under 900 | one column, the numbers first, the day below; the page scrolls | one column |
| 900–1599 | the day stands still on the left, sections one under the other on the right | summary beside categories and three blocks side by side from 1080 on, else one column |
| 1600 and more | the right side in columns: summary beside categories, then Browser, Apps, Games side by side | as before, over the full width |

From 1600px on, both also: what happens now moves from its band into the header; the period controls stand next to the date and the level switch at the right edge; Detailed shows Browser and Apps side by side; Settings has two columns. In Ledger, Reports and Privacy get two columns too. A section never keeps an empty margin: it is as wide as its pane or shares the row. A line parts columns.

**Floor.** Text at least 4.5:1 on its background; targets at least 24px; nothing wider than the window from 800px on.

## Where the app differs from the prototype

Agreed with the owner while testing, after the prototype was approved (Dec 22); the app is right, not the prototype:

- Levels: **Compact and Detailed** only. A block's ⋯ menu offers "Default".
- The state filter is named **"Blocks show"**; it changes the blocks' numbers and lists, and an empty block stays in its place.
- The day strip zooms, pans and marks a Shift-drag range, also on the dashboard. The timeline's strips look like it.
- The background has two named lanes, **On screen** and **Sound only**, each stretch hoverable. Where sources of a lane overlap, a second thin row lies under the first.
- Categories: an explanation line, a framed section per sub-category with its color and own time, one "Add rule" dialog, Uncategorized split by kind with a search, "Default colors" in the tree.
- The hour grid ("When you use the PC") shows its empty cells.
- The weekly report colors its changes.
- Settings (P.3): "Reset" stands on a row only while its setting is not the default; a search shows the real rows, with the found words marked. A new setting is a name in `settings/names.ts` and a row (`SettingSwitch`, `SettingChoice`).
- "How to read this page" was removed (DS.2.5).

## Theme

Dark (default), light, or as in Windows (`ui.theme`, SPEC §9.1). The script puts `data-theme` on `:root`; the light values are the last block of `tokens.css`, for the same names, so components need no change. Sections are white, the header and the left pane slightly grey, the menu the darkest. The overlay never gets `data-theme`: it is always dark. A new color token needs a light value (a test says so), and what draws with values instead of styles (ECharts) draws again on `useShownTheme()`.

**Colors the user picks.** A category's color goes through `drawn()` (`site/color.ts`): in the light theme its lightness is at most `--color-l-most`, else yellow would be lost on white. Text or an icon on a color of its own (a site badge, a switch) is `--on-color`, white in both. Text that warns is `--warning`, not `--state-afk`: that one is too pale for text on white.

| Token | Light |
| --- | --- |
| `--bg` | `#f6f6f8` |
| `--sidebar` | `#ebecef` |
| `--card` | `#ffffff` |
| `--border` | `#d3d5db` |
| `--raised` | `#dcdee4` |
| `--nav-current` | `#d9dbe1` |
| `--track` | `#e7e9ed` |
| `--track-strong` | `#8b909b` |
| `--no-data-hatch` | `#cdd0d7` |
| `--hover` | `rgb(20 24 34 / 6%)` |
| `--picked` | `rgb(20 24 34 / 11%)` |
| `--key` | `#25272c` |
| `--key-hover` | `#0d0e10` |
| `--key-text` | `#ffffff` |
| `--scrim` | `rgb(30 33 41 / 40%)` |
| `--text` | `#24262b` |
| `--text-strong` | `#0c0d0f` |
| `--text-secondary` | `#383b42` |
| `--muted` | `#5a5e67` |
| `--muted-control` | `#50545c` |
| `--faint` | `#5f636c` |
| `--disabled` | `#757a85` |
| `--accent` | `#2c5fdb` |
| `--accent-soft` | `rgb(44 95 219 / 14%)` |
| `--link` | `#2453c2` |
| `--state-active` | `#3b6ff0` |
| `--state-passive` | `#0c8f83` |
| `--state-afk` | `#c96700` |
| `--state-background` | `#c93f97` |
| `--state-away` | `#7a8190` |
| `--state-desktop` | `#5d6473` |
| `--state-pending` | `rgb(59 111 240 / 38%)` |
| `--level-0` | `rgb(4 124 88)` |
| `--level-1` | `rgb(95 145 10)` |
| `--level-2` | `rgb(100 116 139)` |
| `--level-3` | `rgb(190 71 5)` |
| `--level-4` | `rgb(214 45 45)` |
| `--now` | `#7c4fe0` |
| `--now-text` | `#5a33b8` |
| `--danger` | `#b02424` |
| `--warning` | `#8f4a00` |
| `--color-l-most` | `0.71` |

## Tokens

`tokens.css` holds two sets: `:root`, the earlier look, used by the overlay and the popup, and `:root[data-window="main"]` (`index.html` carries the attribute), which replaces some values for the main window. The tables give the main window's value, and the other one where it differs.

### Surfaces

| Token | Main window | Overlay, popup | Use |
| --- | --- | --- | --- |
| `--bg` | `#1f2023` | `#0f1115` | header, left pane, Now bar |
| `--sidebar` | `#28292d` | `#13161c` | menu |
| `--card` | `#18191b` | `#171a21` | sections |
| `--border` | `#45474d` | `#232733` | lines between panes and sections, frames under the mouse |
| `--raised` | `#3a3c42` | `#262c3a` | selected part of a segmented control, grey letter tile |
| `--nav-current` | `#404249` | `#1e2433` | current menu item |
| `--track` | `#303237` | `#1d212b` | empty strip |
| `--track-strong` | `#666a73` | — | row bars |
| `--no-data-hatch` | `#41444c` | `#2b303c` | stripes over `--track`: no data on the day strip |
| `--hover` | white 8 % | — | whatever is under the mouse |
| `--key`, `--key-hover`, `--key-text` | `#f1f2f4`, `#ffffff`, `#18191b` | — | the main button |

### Text

| Token | Main window | Overlay, popup | Use |
| --- | --- | --- | --- |
| `--text` | `#e8eaef` | same | body text |
| `--text-strong` | `#ffffff` | same | main number, chosen control, current menu item |
| `--text-secondary` | `#d9dbe0` | `#c9ced8` | section numbers, legend names |
| `--muted` | `#b0b3ba` | `#9aa1ad` | labels, sublines, percentages |
| `--muted-control` | `#babdc4` | `#a3aab7` | unselected controls and menu items |
| `--faint` | `#aeb1b9` | `#8f96a3` | axis labels, fine print |
| `--disabled` | `#868e9f` | `#788090` | disabled controls |

### Accent and states

| Token | Value | Use |
| --- | --- | --- |
| `--accent` | `#6091ff` | focus ring, logo arc, primary emphasis |
| `--accent-soft` | `rgb(91 140 255 / 20%)` | overlay state badge |
| `--link` | `#9db8ff` | links |
| `--state-active` | `#6091ff` | active time |
| `--state-passive` | `#2dd4bf` | passive time |
| `--state-afk` | `#f5a524` | AFK time |
| `--state-away` | `#7b8293` (overlay, popup `#6e7585`) | away time (timeline gaps) |
| `--state-desktop` | `#8a919e` | desktop time, no app in front (day strip) |
| `--state-pending` | `rgb(91 140 255 / 40%)` | live tentative time (faded active): summary bar, strip |
| `--now` | `#a78bfa` | the row in front only (task 4.10.4): its bar and dot; no state or other element uses this violet |
| `--now-text` | `#d8ccff` | that row's name, time and NOW word |
| `--danger` | `#ff8080` (overlay, popup `#ff6b6b`) | error text, the tag "Ignore" |
| `--warning` | `#f5a524` | text that warns |
| `--on-color` | `#ffffff` | on a site badge, on a switch |
| `--scrim` | the header at 75 % | behind a dialog |

The state colors are the same everywhere: summary bar, block bars, legends and the day strip. The classes `.active`, `.passive`, `.afk`, `.away` and `.desktop` set the matching background. Charts (ECharts) take colors as values, so they read the tokens at draw time (`token()` in `app/src/charts/echarts.ts`). ECharts tooltips are not used: they render inside the (clipped) chart element; charts draw their own tooltips in React.

### Shape

| Token | Value |
| --- | --- |
| `--radius-control` | 10px (buttons, segmented controls, menu items) |
| `--radius-row` | 8px (a row under the mouse; main window) |
| `--radius-control-inner` | 7px (buttons inside a segmented control) |
| `--radius-swatch` | 3px (legend swatches, state bar) |
| `--radius-small` | 4px (mini day strip, small site tile) |
| `--radius-strip` | 8px (day strip) |
| `--radius-panel` | 12px (overlay panels) |
| `--radius-badge` | 5px (overlay state badge, site tile) |
| `--radius-pill` | 999px (overlay mini pill, state dots, row bars) |

Font sizes are tokens too, in the main window: `--font-size-fine` 13px, `--font-size-label` 15px, `--font-size-body` 16px, `--font-size-heading` 17px, `--font-size-number` 20px, `--font-size-title` 26px, `--font-size-summary` 60px, `--font-size-micro` 11px (the NOW word). The overlay and popup: fine 12, label 13, body 14, title 30, summary 44, and `--font-size-tiny` 9px (small site tile), `--font-size-micro` 11px (overlay state badge, site tile), `--font-size-clock` 24px (overlay session clock).

The summary table's bars are 6px high, a block's state bar and the row bars 3px. Segments sit 2px apart.

**Top lists in blocks** (tasks 4.6, DS.2.1): rows as under "Rows"; sites show their initial on their color `--site-1..10`, picked from the domain by a hash (task 4.6.2; the same color in the block, Detailed, the popup and the overlay, where it is 14px); "Private time" a lock icon and "Browser pages" a browser-window icon on `--raised`; apps and "No site data" a grey initial (`--raised`, `--text-secondary`); the name (ellipsis) and the time; under each, the bar indented 34px, scaled to the largest row. "+ N more" in `--link`.

### Type

| Token | Font | Use |
| --- | --- | --- |
| `--font-display` | Space Grotesk (variable) | headings, big numbers, brand |
| `--font-body` | Inter (variable) | everything else |

Both are bundled from npm (`@fontsource-variable/inter`, `@fontsource-variable/space-grotesk`) and served from the app, with Segoe UI as the fallback. The sizes are under "Type" above and come from the tokens; some older raw sizes are still to be moved (AUDIT U6). Numbers use `tabular-nums`. Durations never break inside a "<number> <unit>" pair (no-break spaces); the summary number shrinks with its section (`min(…, 11cqi)`) so a long live time stays on one line.

### Spacing

`--space-1` … `--space-8` = 4, 8, 12, 16, 20, 24, 28, 32 px. Sections have 24px at the sides and touch; blocks side by side are parted by a 1px line.

## Layout

- **Sidebar** (220px): logo + "Activity Tracker", then the menu items (icon + label, 40px high). Screens that don't exist yet are disabled. It is fixed to the window height (task 4.10.1): only the main column scrolls, so the tracking box and Pause stay visible on long pages.
- **Header**: a `--bg` band with the title ("Today", "Yesterday", "This week", "This month", or the date for other ranges); under it the date with a calendar icon, which opens the calendar. On the right the Day/Week/Month/Custom segmented control, ◀ ▶, "Today", and the Compact/Detailed segmented control. Timeline's title is "Timeline · Today".
- **Summary**: "At the PC today", the big used time (its seconds smaller), "Most of it: …", then the states as a table: swatch, name and meaning, a 6px bar, time, %; below, "Not counted: …" in `--faint`.
- **Blocks** (Browser, Games, Apps): icon + title, the number on the right, below it "used" or, for Games, a thin played/passive/AFK bar and "played · open …", then the list. Side by side where there is room.
- **Now bar** (today only): a `--bg` band, see "What happens now".
- **Seconds**: with "Show seconds" on (task 4.10.1; off in a new database) every duration shows seconds ("54 min 12 s"); live ones tick. Numbers use `tabular-nums` so they do not shift. In the Browser block's top sites and the Detailed lists only the row of the site in front (and its page in front) ticks (task 4.10).
- **Pending**: live tentative time shows in `--state-pending` as a fourth row of the summary table, and at the end of the strip (then "Pending" joins the strip legend). The strip never absorbs a pending bar.
- **Now highlight** (task 4.10.4): on Today's day view the row in front (site, page, app, game, alias, Private time) is marked as under "What happens now". In Detailed both the parent and the current child are marked. The row keeps its place.
- **Background section** (task 5.7): the title (17px/500 display) with "Not counted in used time" in `--muted`; on the right "On screen" and "Sound only", label over the value. No state color: it is not used time.
- **Settings rows** (task 7.12.2): name and a hint in the fine size at the left, the control at the right, framed, 34px high; no lines between rows, a row lights up under the mouse. From 1600px cards stand in two columns (Look is two rows tall). About is centered. Tables show a badge before each name, a line only under the head.
- **Settings → Passive and Background** (task 7.12.4): sub-pages as a segmented control; lists are tables with text buttons in `--link`, long ones continue in a window; below 640 px of width a row stacks into a block with the column names; inherited seconds show as the placeholder.
- **Detailed lite** (task 4.9): summary, then the timeline, then the three blocks one per row. Each list uses the top-list rows with a 20px chevron button before the tile (`--muted`, `--hover` under the mouse, turned 90° when open; a blank 20px space on rows that do not open), bars indented 64px. Children sit 64px in, behind a 1px `--border` line, rows without a tile; a missing title shows "No title" in `--muted` italics; hovering a page shows its title and URL. Games show "2 h played · AFK 3 min" (AFK in `--muted`). "+ 55 more" is a text button in `--link`; it opens the whole list in a wide dialog with its own scroll and Close. A game's row opens to its sessions. App and alias tiles are colored from their name, as site tiles are.
- **Day timeline**: a "Whole day / Active hours" segmented control on the right of the card head (task 4.8; Active hours fits the strip to the tracked span, rounded out to the hour, with hour labels for that span); a 40px strip, colored by state (desktop time in `--state-desktop`). Where there is no data the strip shows diagonal `--no-data-hatch` stripes on `--track`; the rest of today after now is plain `--track`. Legend under the strip: the five states plus "No data" (hatched swatch); hour labels every 4 h from the day start. Bars are smoothed for display (gaps under 60 s closed, bars under 1 min absorbed). Hovering anywhere on the strip shows a tooltip above it (`--raised`, `--border`, 12px) with the exact bar nearest the cursor (within 8px) or the no-data stretch. It goes below the strip when the legend or the window top leaves no room above. A week shows seven 16px strips labelled by day; a month shows none.

## Not built yet

These elements of the older mockups belong to later tasks: app and game names under the block numbers and everything in the Detailed mockup beyond the lists of Detailed lite (heatmap, sessions, focus: phase 7).

## Overlay (SPEC §9.10, tasks 3.12, 4.7.1, 4.7.2)

Mockup: `design/design-overlay.html`. Panels are 236px wide and grow with long names up to 300px (Rust sends the two widths with the content and they become `--overlay-panel-min` / `--overlay-panel-max` in the overlay window, not in `tokens.css`; the app name is cut first, then the site, never times), `--radius-panel`, background `--bg` faded by the opacity setting (default 85 %; text is never faded), a 1px border of `--text-strong` at 8 %, padding 12px 14px. A state dot (8px, `--radius-pill`, state color) leads the app name (13px/600).

- **A Mini pill:** one line in a `--radius-pill` panel, padding 7px 12px: dot, name (with a site shown: the site with its badge instead of the browser name, task 4.10.2), session clock (Space Grotesk 600), "· AFK 4 min" in `--muted`.
- **B Card:** header (dot, name, state badge 11px/600 in `--link` on `--accent-soft`, `--radius-badge`); session clock 24px/700 Space Grotesk; today's state bar 5px with 2px gaps; the total "At the PC today · 5 h 12 min · AFK 42 min" (12px `--text-secondary`); the app-today line "Chrome · 8 min · AFK 0 s" (games "Aion 2 · played 2 h 5 min · AFK 3 min") and, for browsers, the site line "youtube.com · 7 min" with the 14px site badge, 12px `--muted` (task 4.7.2). App names drop a vendor prefix ("Google Chrome" → "Chrome"); only the name, then the site, is cut with "…", never labels or times.
- **C Blocks:** header (dot, name, session clock right); Browser / Games / Apps rows (12px label, value right) over a 4px bar on `--border`, scaled to the largest; footer "At the PC today · 5 h 12 min" 12px `--muted`.
- Session time is a compact clock (task 4.10.5): `0:22`, `12:05`, `1:02:33` (hours only from the first hour on); other durations as elsewhere, with seconds when "Show seconds" is on (default, task 4.7.2). **Combined** (task 4.7.2): the header / session and today's total appear once, in the first widget that has them; later widgets leave those rows out. Stacked panels sit 8px apart, share the widest width and hug their corner's side. Move mode: dashed `--accent` frame and a Done / Cancel bar.

**Contrast (R.17.8).** `app/scripts/contrast.test.ts` reads `tokens.css` and checks all three sets: text tokens at least 4.5:1 on every surface (in the main window: on `--bg`, `--sidebar`, `--card`; on a chosen control only `--text`, `--text-strong`, `--text-secondary`), state colors at least 3:1 on the track and the card, disabled text 3:1, white on each site badge 4.5:1. A new color token goes into that list.

**Keyboard.** The pause menu: ArrowDown/ArrowUp/Home/End move between items, Escape closes and returns the focus to the arrow button. A day strip is a focus stop: Left/Right move a cursor from bar to bar, Home/End jump to the first and last, Escape hides the details; the tooltip shows the bar under the cursor.
