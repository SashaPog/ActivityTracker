# Design system

The UI's visual rules. **Every UI task uses these tokens**: the CSS variables in `app/src/styles/tokens.css`. Do not put raw colors, radii or font stacks anywhere else. When a new value is needed, add a token here and in `tokens.css` in the same change.

DS.1 (the new page design): three complete clickable designs in `docs/design/ds1/` (`index.html` links them; `README.md` says what each shows and what is open). Version 1 proposes the light theme and the tokens `--level-0…4` and `--cat-1…11` in `v1/theme.css`. Until a design is chosen, the rules below stay as they are.

Mockups (`docs/design/`): `design-compact.html` and `design-detailed.html` (dashboard, phase 3 / 7), `design-overlay.html` (overlay widgets, §9.10), `design-p4-dashboard.html`, `design-p4-popup.html` and `design-p4-settings.html` (phase 4: Browser block with top sites, Now bar site, popup, Settings → Tracking; only the parts marked "NEW" changed, numbers and IDs are placeholders), `design-now-highlight.html` (task 4.10.4: the "Now" highlight of the row in front). They come from another design tool. Read them for the visual design only; ignore `<x-dc>`, `<sc-for>`, `{{...}}` and the script block. They load Google Fonts; the app must not (no network, CLAUDE.md), so the fonts are bundled (see Type).

## Theme

Dark only for now (`color-scheme: dark`). A light theme that follows the system setting is planned in the polish phase (task P.2): a second set of values for the same tokens under `prefers-color-scheme: light`, so components need no change.

## Tokens

### Surfaces

| Token | Value | Use |
| --- | --- | --- |
| `--bg` | `#0f1115` | page background |
| `--sidebar` | `#13161c` | left nav |
| `--card` | `#171a21` | cards, segmented-control track, icon buttons |
| `--border` | `#232733` | 1px border of cards, nav and controls |
| `--raised` | `#262c3a` | raised / selected control |
| `--nav-current` | `#1e2433` | current nav item |
| `--track` | `#1d212b` | empty bar or strip background |
| `--no-data-hatch` | `#2b303c` | stripes over `--track`: no data on the day strip |

### Text

| Token | Value | Use |
| --- | --- | --- |
| `--text` | `#e8eaef` | body text |
| `--text-strong` | `#ffffff` | selected control, current nav item |
| `--text-secondary` | `#c9ced8` | card titles, legend names |
| `--muted` | `#9aa1ad` | labels, sublines, percentages |
| `--muted-control` | `#a3aab7` | unselected controls and nav items |
| `--faint` | `#8a919e` | axis labels, fine print |
| `--disabled` | `#4a505c` | disabled controls |

### Accent and states

| Token | Value | Use |
| --- | --- | --- |
| `--accent` | `#5b8cff` | focus ring, logo arc, primary emphasis |
| `--accent-soft` | `rgb(91 140 255 / 20%)` | halo around a live dot |
| `--link` | `#9db8ff` | links |
| `--state-active` | `#5b8cff` | active time |
| `--state-passive` | `#2dd4bf` | passive time |
| `--state-afk` | `#f5a524` | AFK time |
| `--state-away` | `#3a404d` | away time (timeline gaps) |
| `--state-desktop` | `#5c6370` | desktop time, no app in front (day strip) |
| `--state-pending` | `rgb(91 140 255 / 40%)` | live tentative time (faded active): summary bar, strip |
| `--now` | `#a78bfa` | the row in front only (task 4.10.4): its bar, left stripe and NOW pill; no state or other element uses this violet |
| `--now-tint` | `rgb(167 139 250 / 10%)` | that row's background |
| `--now-glow` | `rgb(167 139 250 / 70%)` | glow around its bar (`0 0 8px`) |
| `--now-ink` | `#1a1033` | NOW pill text and pulse dot |
| `--now-text` | `#d8ccff` | that row's time |
| `--danger` | `#ff6b6b` | error text |

The state colors are the same everywhere: summary bar, block bars, legends and the day strip. The classes `.active`, `.passive`, `.afk`, `.away` and `.desktop` set the matching background. Charts (ECharts) take colors as values, so they read the tokens at draw time (`token()` in `app/src/charts/echarts.ts`). ECharts tooltips are not used: they render inside the (clipped) chart element; charts draw their own tooltips in React.

### Shape

| Token | Value |
| --- | --- |
| `--radius-card` | 16px |
| `--radius-control` | 10px (buttons, segmented controls, nav items) |
| `--radius-control-inner` | 7px (buttons inside a segmented control) |
| `--radius-swatch` | 3px (legend swatches) |
| `--radius-strip` | 8px (day strip) |
| `--radius-panel` | 12px (overlay panels) |
| `--radius-badge` | 5px (overlay state badge) |
| `--radius-pill` | 999px (overlay mini pill, state dots) |

Bars are pill-shaped (radius = half their height): 14px for the summary bar, 6px for the thin bars in block cards. Segments sit 2px apart.

**Top lists in block cards** (task 4.6, mockup `design/design-p4-dashboard.html`): rows 13px with a 20px tile (`--radius-badge`, 11px/700): sites show their initial in white on their color `--site-1..10`, picked from the domain by a hash (task 4.6.2; the same color in the block, Detailed lite, the popup and the overlay, where it is 14px); "Private time" a lock icon and "Browser pages" a browser-window icon on `--raised`; apps and "No site data" a grey initial (`--raised`, `--text-secondary`); the name (ellipsis) and the time in `--text-secondary`; under each, a 4px `--accent` bar on `--track`, indented 30px, scaled to the largest row. "+ N more" in `--link`.

### Type

| Token | Font | Use |
| --- | --- | --- |
| `--font-display` | Space Grotesk (variable) | headings, big numbers, brand |
| `--font-body` | Inter (variable) | everything else |

Both are bundled from npm (`@fontsource-variable/inter`, `@fontsource-variable/space-grotesk`) and served from the app, with Segoe UI as the fallback. Sizes: page title and block number 30px/700 (`--font-size-title`); summary number 44px/700 (`--font-size-summary`); card title and body 14px (`--font-size-body`); labels and controls 13px (`--font-size-label`); fine print 12px (`--font-size-fine`). New CSS uses these tokens; the older raw sizes are still to be moved (AUDIT U6). Numbers use `tabular-nums`. Durations never break inside a "<number> <unit>" pair (no-break spaces); the summary and block numbers shrink with their card (`min(…, 11cqi)`, `min(…, 12cqi)`) so a long live time stays on one line.

### Spacing

`--space-1` … `--space-8` = 4, 8, 12, 16, 20, 24, 28, 32 px. The main column uses 28/32px padding and 20px between sections; cards use 20–24px padding; grids use 16px gaps.

## Layout

- **Sidebar** (220px): logo + "Activity Tracker", then the nav items (icon + label, 44px high). Screens that don't exist yet are disabled. It is fixed to the window height (task 4.10.1): only the main column scrolls, so the tracking box and Pause stay visible on long pages.
- **Header**: the title ("Today", "This week", "This month", or the date for other ranges) with the date and "day starts at 04:00" below it. On the right: the Day/Week/Month segmented control, ◀ ▶ icon buttons, "Today", and the Compact/Intermediate/Detailed segmented control.
- **Summary card**: "Used today" with the big used time; away and desktop time below it ("not counted"); the stacked active/passive/AFK bar with a three-column legend (duration + %).
- **Block cards** (Browser, Games, Apps): icon + title, big number, a subline. Browser and Apps show used time with "used"; Games shows played (active) time with a thin played/passive/AFK bar and "played · open …".
- **Now bar** (today only): a `--card` bar with a state-colored dot and `--accent-soft` halo, "Now", the app (or alias, "Private time", "Desktop", "Locked"), a state badge (`--raised`, `--link` text), the time with it, and on the right in `--faint` "last 40 s pending · no input" while there is shown pending time.
- **Seconds**: with "Show seconds" on (default, task 4.10.1) every duration shows seconds ("54 min 12 s"); live ones tick. Numbers use `tabular-nums` so they do not shift. In the Browser block's top sites and the Detailed lists only the row of the site in front (and its page in front) ticks (task 4.10).
- **Pending**: live tentative time shows in `--state-pending` as a fourth part of the summary bar and legend, and at the end of the strip (then "Pending" joins the strip legend). The strip never absorbs a pending bar.
- **Now highlight** (task 4.10.4, mockup `design-now-highlight.html`): on Today's day view the row in front (site, page, app, game, alias, Private time) gets `--now-tint` behind it with `--radius-swatch`, a 3px `--now` stripe on its left (inset shadow), the name bold in `--text-strong`, a NOW pill after the name (10px/700, letter-spacing .06em, `--now` background, `--now-ink` text, a 6px dot pulsing over 1.4 s; no pulse with `prefers-reduced-motion`), the time bold in `--now-text`, and its bar in `--now` with `--now-glow`. In Detailed both the parent and the current child are marked; the parent's tint covers only its own row and bar, not its open children. The row keeps its place: the highlight's padding is offset by a negative margin.
- **Background card** (task 5.7): the card title (17px/600 display) with "Not counted in used time" in `--muted`; on the right "Watching" and "Listening", label over a 16px/600 value. No state color: it is not used time.
- **Settings → Tracking → Apps** (task 5.5): per app its name (600) with a "Reset" text button in `--link` once something is changed, below it the labelled controls (kind, seconds, passive), which wrap; inherited seconds show as the placeholder.
- **Detailed lite** (task 4.9): summary, then the timeline, then the three block cards one per row. Each list uses the top-list rows with a 20px chevron button before the tile (`--muted`, `--raised` on hover, turned 90° when open; a blank 20px space on rows that do not open), bars indented 60px. Children sit 60px in, behind a 1px `--border` line, rows without a tile; a missing title shows "No title" in `--muted` italics; hovering a page shows its title and URL. Games show "2 h played · AFK 3 min" (AFK in `--muted`). "Show 20 more (55 left)" is a text button in `--link`, the count in `--muted`.
- **Day timeline**: a "Whole day / Active hours" segmented control on the right of the card head (task 4.8; Active hours fits the strip to the tracked span, rounded out to the hour, with hour labels for that span); a 40px strip, colored by state (desktop time in `--state-desktop`). Where there is no data the strip shows diagonal `--no-data-hatch` stripes on `--track`; the rest of today after now is plain `--track`. Legend: the five states plus "No data" (hatched swatch); hour labels every 4 h from the day start. Bars are smoothed for display (gaps under 60 s closed, bars under 1 min absorbed). Hovering anywhere on the strip shows a tooltip above it (`--raised`, `--border`, 12px) with the exact bar nearest the cursor (within 8px) or the no-data stretch. It goes below the strip when the legend or the window top leaves no room above. A week shows seven 16px strips labelled by day; a month shows none.

## Not built yet

These mockup elements belong to later tasks: app and game names under the block numbers (Intermediate, task 7.4; the Browser block's top sites exist since 4.6) and everything in the Detailed mockup beyond the lists of Detailed lite (heatmap, sessions, focus: phase 7).

## Overlay (SPEC §9.10, tasks 3.12, 4.7.1, 4.7.2)

Mockup: `design/design-overlay.html`. Panels are 236px wide and grow with long names up to 300px (`--overlay-panel-min` / `--overlay-panel-max`; the app name is cut first, then the site, never times), `--radius-panel`, background `--bg` faded by the opacity setting (default 85 %; text is never faded), a 1px border of `--text-strong` at 8 %, padding 12px 14px. A state dot (8px, `--radius-pill`, state color) leads the app name (13px/600).

- **A Mini pill:** one line in a `--radius-pill` panel, padding 7px 12px: dot, name (with a site shown: the site with its badge instead of the browser name, task 4.10.2), session clock (Space Grotesk 600), "· AFK 4 min" in `--muted`.
- **B Card:** header (dot, name, state badge 11px/600 in `--link` on `--accent-soft`, `--radius-badge`); session clock 24px/700 Space Grotesk; today's state bar 5px with 2px gaps; the total "Used today · 5 h 12 min · AFK 42 min" (12px `--text-secondary`); the app-today line "Chrome · 8 min · AFK 0 s" (games "Aion 2 · played 2 h 5 min · AFK 3 min") and, for browsers, the site line "youtube.com · 7 min" with the 14px site badge, 12px `--muted` (task 4.7.2). App names drop a vendor prefix ("Google Chrome" → "Chrome"); only the name, then the site, is cut with "…", never labels or times.
- **C Blocks:** header (dot, name, session clock right); Browser / Games / Apps rows (12px label, value right) over a 4px bar on `--border`, scaled to the largest; footer "Used today · 5 h 12 min" 12px `--muted`.
- Session time is a compact clock (task 4.10.5): `0:22`, `12:05`, `1:02:33` (hours only from the first hour on); other durations as elsewhere, with seconds when "Show seconds" is on (default, task 4.7.2). **Combined** (task 4.7.2): the header / session and today's total appear once, in the first widget that has them; later widgets leave those rows out. Stacked panels sit 8px apart, share the widest width and hug their corner's side. Move mode: dashed `--accent` frame and a Done / Cancel bar.
