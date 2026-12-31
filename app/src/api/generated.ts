// Generated from the Rust types by `pnpm types:update`. Don't edit.

export type Alias = { id: number, name: string, };

/**
 * One seen app in Settings → Tracking (SPEC §9.7).
 */
export type AppInfo = { id: number, name: string, exe_name: string, kind: AppKind, kind_manual: boolean, 
/**
 * What "Automatic" gives.
 */
auto_kind: AppKind, 
/**
 * Its own threshold and signals; `null` uses the defaults below.
 */
threshold_s: number | null, signals: PassiveSignals | null, 
/**
 * What its kind gives.
 */
default_threshold_s: number, default_signals: PassiveSignals, };

/**
 * An app kind (`apps.kind`, SPEC §4.2) as the UI sends and gets it.
 */
export type AppKind = "app" | "browser" | "game" | "system";

/**
 * What is in front and its time today (task 3.12.1).
 */
export type AppLine = { label: NowLabel, used_ms: number, afk_ms: number, site: SiteToday | null, };

/**
 * When the overlay hides by itself.
 */
export type AutoHide = "off" | "games";

/**
 * `available` is false in the dev flavour (no toggle there).
 */
export type Autostart = { available: boolean, enabled: boolean, };

/**
 * Why the user is away (`segments.away_reason`).
 */
export type AwayReason = "lock" | "sleep" | "shutdown" | "disconnect" | "unknown";

/**
 * `stats_background` result: time in the background layers in ms (SPEC
 * §8), never part of used time.
 */
export type Background = { range: TimeRange, watch_ms: number, audio_ms: number, };

/**
 * Time something played beside the window in front.
 */
export type BackgroundSpan = { start_ms: number, end_ms: number, 
/**
 * A video that can be seen, else sound only.
 */
watched: boolean, };

/**
 * A dashboard block (SPEC §9.2).
 */
export type Block = "browser" | "games" | "apps";

/**
 * `stats_blocks` result: the totals of each dashboard block.
 */
export type Blocks = { range: TimeRange, browser: Times, games: Times, apps: Times, };

/**
 * One browser's row in Settings → Tracking.
 */
export type BrowserLink = { 
/**
 * `chrome`, `edge`, … (registration ids).
 */
id: string, name: string, state: LinkState, ext_version: string | null, last_message_ms: number | null, 
/**
 * Connected extensions of this browser: one per profile (task 4.12).
 */
profiles: number, 
/**
 * "Allow in Incognito" over those: `Some(true)` only if every one
 * reports it on, `Some(false)` if any reports it off, `None` if none
 * reports it (extensions before 0.4.1).
 */
incognito_allowed: boolean | null, 
/**
 * Whether this browser's registry key points at our host manifest.
 */
host_registered: boolean, };

/**
 * Settings → Tracking → Browser extension (task 4.7).
 */
export type BrowserStatus = { 
/**
 * This flavour's extension ID.
 */
extension_id: string, 
/**
 * The app's version, which the extension's should match (task 5.9).
 */
app_version: string, 
/**
 * Per-browser link state, in a fixed order.
 */
browsers: Array<BrowserLink>, 
/**
 * The last registration's error, if it failed.
 */
register_error: string | null, 
/**
 * The bundled extension folder to load unpacked, if it exists.
 */
extension_dir: string | null, };

/**
 * Used time of a range by category and productivity.
 */
export type CategoriesOverview = { categories: Array<CategoryTime>, uncategorized_ms: number, private_ms: number, 
/**
 * Time of each level, "Focus work" first.
 */
levels: number[], total_ms: number, entries: Array<CategoryEntry>, 
/**
 * For a range of two days or more, each day up to today.
 */
days: Array<CategoryDay>, };

export type CategoriesPage = { 
/**
 * By parent, then by their place among the siblings.
 */
categories: Array<Category>, rules: Array<CategoryRule>, 
/**
 * The names of the five productivity levels.
 */
levels: Array<string>, 
/**
 * What "Undo last change" would do; none if there is nothing to take back.
 */
undo: CategoryUndo | null, aliases: Array<CategoryAlias>, conflicts: Array<CategoryConflict>, };

export type Category = { id: number, parent: number | null, name: string, color: string, 
/**
 * The default level, 0 to 4.
 */
productivity: number, };

export type CategoryAlias = { id: number, name: string, category: number | null, };

/**
 * A change to the tree or the rules.
 */
export type CategoryChange = { "kind": "add_category", parent: number | null, name: string, color: string, productivity: number, } | { "kind": "edit_category", id: number, name: string, color: string, productivity: number, } | { "kind": "move_category", id: number, parent: number | null, index: number, } | { "kind": "delete_category", id: number, to: number | null, } | { "kind": "save_rule", rule: CategoryRuleDraft, } | { "kind": "save_rules", rules: Array<CategoryRuleDraft>, } | { "kind": "delete_rule", id: number, } | { "kind": "move_rule_up", id: number, others: number[], } | { "kind": "reset_colors" };

/**
 * A rule that loses against one that says otherwise.
 */
export type CategoryConflict = { rule: number, loses_to: number, };

export type CategoryDay = { day: string, categories: Array<CategoryTime>, uncategorized_ms: number, private_ms: number, };

export type CategoryEntry = { kind: EntryKind, category: number | null, name: string, 
/**
 * The exe or the domain; empty for alias and private time.
 */
value: string, ms: number, 
/**
 * Its time at each productivity level, "Focus work" first.
 */
level_ms: number[], 
/**
 * An app that is a game.
 */
game: boolean, rules: number[], pages: Array<CategoryPage>, };

export type CategoryHit = { entry: CategoryEntry, 
/**
 * The title or address that holds the text, if the name does not.
 */
found_in: string | null, };

/**
 * What a category rule looks at.
 */
export type CategoryMatch = "app_kind" | "app" | "title" | "domain" | "url_prefix";

/**
 * Used time that changes its category or its productivity.
 */
export type CategoryMove = { ms: number, from: CategorySide, to: CategorySide, };

export type CategoryPage = { title: string, url: string | null, ms: number, };

export type CategoryPreview = { 
/**
 * The most time first.
 */
moves: Array<CategoryMove>, activities: number, 
/**
 * The recorded time that the saved rules match.
 */
covers_ms: number, };

export type CategoryRule = { id: number, rank: number, match_type: CategoryMatch, pattern: string, title_contains: string | null, category: number | null, productivity: number | null, enabled: boolean, };

/**
 * A rule as typed.
 */
export type CategoryRuleDraft = { id: number | null, match_type: CategoryMatch, pattern: string, title_contains: string | null, category: number | null, productivity: number | null, enabled: boolean, };

/**
 * A category and a productivity level.
 */
export type CategorySide = { category: number | null, level: number, };

export type CategoryTime = { id: number, 
/**
 * With its sub-categories.
 */
total_ms: number, 
/**
 * Of this category alone.
 */
own_ms: number, };

/**
 * The next undo step: when its change was made and what comes of it.
 */
export type CategoryUndo = { made_ms: number, removes: Array<CategoryRule>, restores: Array<CategoryRule>, 
/**
 * As they will be again.
 */
reverts: Array<CategoryRule>, };

export type Commands = {
stats_summary: { args: { range: RangeArg; untilMs?: number | null }; result: Summary };
stats_background: { args: { range: RangeArg; untilMs?: number | null }; result: Background };
stats_blocks: { args: { range: RangeArg; untilMs?: number | null }; result: Blocks };
stats_top: { args: { query: TopQuery }; result: Top };
stats_block_detail: { args: { query: DetailQuery }; result: Detail };
stats_strips: { args: { range: RangeArg; untilMs?: number | null }; result: Strips };
stats_rail: { args: { range: RangeArg; untilMs?: number | null }; result: Rail };
stats_days: { args: { range: RangeArg; untilMs?: number | null }; result: Days };
stats_current_day: { args: undefined; result: string };
live_set_detail: { args: { on: boolean }; result: void };
live_now: { args: undefined; result: Live | null };
record_again: { args: undefined; result: void };
categories_get: { args: undefined; result: CategoriesPage };
categories_change: { args: { change: CategoryChange }; result: void };
categories_preview: { args: { change: CategoryChange }; result: CategoryPreview };
categories_undo: { args: undefined; result: boolean };
categories_levels: { args: { names: Array<string> }; result: void };
categories_alias: { args: { alias: number; category?: number | null }; result: void };
categories_overview: { args: { range: RangeArg }; result: CategoriesOverview };
categories_search: { args: { text: string }; result: Array<CategoryHit> };
categories_uncategorized: { args: undefined; result: Array<CategoryEntry> };
stats_timeline: { args: { range: RangeArg }; result: Timeline };
stats_focus: { args: { range: RangeArg }; result: Focus };
stats_switches: { args: { range: RangeArg }; result: Switches };
stats_heatmap: { args: { range: RangeArg }; result: Heatmap };
stats_game_sessions: { args: { range: RangeArg }; result: GameSessions };
stats_played: { args: { range: RangeArg }; result: Played };
report_get: { args: { week?: string | null; detailed: boolean }; result: Report };
widget_today: { args: undefined; result: WidgetToday };
widget_close: { args: { dashboard: boolean }; result: void };
modules_get: { args: undefined; result: Array<ModuleInfo> };
modules_set: { args: { key: string; on: boolean }; result: Array<ModuleInfo> };
settings_get: { args: undefined; result: Settings };
settings_defaults: { args: undefined; result: Settings };
windows_clock_24h: { args: undefined; result: boolean };
settings_set: { args: { changes: Partial<Settings> }; result: void };
app_set_kind: { args: { id: number; kind?: AppKind | null }; result: void };
app_update: { args: { id: number; thresholdS?: number | null; signals?: PassiveSignals | null }; result: void };
apps_list: { args: undefined; result: Array<AppInfo> };
counts_get: { args: { part: CountPart }; result: Counts };
counts_turn: { args: { part: CountPart; list?: CountList | null }; result: void };
counts_hide_past: { args: { list: CountList; on: boolean }; result: void };
counts_change: { args: { changeOf: CountListed }; result: void };
counts_add: { args: { part: CountPart; list: CountList; name: string }; result: void };
data_info: { args: undefined; result: DataInfo };
privacy_take_request: { args: undefined; result: RuleRequest | null };
privacy_get: { args: undefined; result: PrivacyPage };
privacy_add: { args: { rule: RuleInput; applyPast: boolean }; result: number };
privacy_update: { args: { id: number; rule: RuleInput }; result: void };
privacy_delete: { args: { id: number; restore: boolean }; result: number };
privacy_search: { args: { text: string }; result: Array<FoundInHistory> };
privacy_covers: { args: { matchType: MatchType; pattern: string }; result: number };
alias_rename: { args: { id: number; name: string }; result: void };
alias_delete: { args: { id: number }; result: void };
private_mode_get: { args: undefined; result: boolean };
private_mode_set: { args: { on: boolean }; result: void };
pin_status: { args: undefined; result: PinStatus };
pin_unlock: { args: { pin: string }; result: PinStatus };
pin_lock: { args: undefined; result: void };
pin_touch: { args: undefined; result: void };
pin_set: { args: { pin: string }; result: PinStatus };
pin_remove: { args: undefined; result: PinStatus };
pin_set_detailed: { args: { on: boolean }; result: PinStatus };
pin_reset: { args: undefined; result: PinStatus };
tracking_status: { args: undefined; result: TrackingStatus };
tracking_pause: { args: { minutes?: number | null }; result: void };
tracking_resume: { args: undefined; result: void };
autostart_get: { args: undefined; result: Autostart };
autostart_set: { args: { on: boolean }; result: void };
browser_reregister: { args: undefined; result: void };
browser_status: { args: undefined; result: BrowserStatus };
overlay_get: { args: undefined; result: OverlayStatus };
overlay_set: { args: { settings: OverlaySettings }; result: OverlayStatus };
overlay_move_start: { args: undefined; result: OverlayStatus };
overlay_move_end: { args: { save: boolean }; result: void };
overlay_ready: { args: undefined; result: void };
};

export type Corner = "top_left" | "top_right" | "bottom_left" | "bottom_right";

/**
 * How many of something there were in an hour or on a day.
 */
export type Count = { 
/**
 * "09:00", or a day.
 */
label: string, count: number, };

/**
 * An app or a site, as the lists name it.
 */
export type CountEntry = { kind: CountKind, id: number, name: string, };

/**
 * What a thing's passive time was mostly for, or where its background time
 * mostly was.
 */
export type CountHow = "mic" | "video" | "sound" | "fullscreen" | "on_screen" | "sound_only";

/**
 * Which block of the page a thing is in.
 */
export type CountKind = "app" | "site" | "game";

/**
 * `block` or `allow`.
 */
export type CountList = "block" | "allow";

/**
 * One thing put into a list, or taken out of it.
 */
export type CountListed = { part: CountPart, list: CountList, 
/**
 * A site, or else an app.
 */
site: boolean, id: number, 
/**
 * Put in, or taken out.
 */
listed: boolean, };

/**
 * `passive` or `background`.
 */
export type CountPart = "passive" | "background";

export type CountSeen = { entry: CountEntry, how: CountHow, ms: number, };

/**
 * One part's page.
 */
export type Counts = { 
/**
 * The list that works; `null`: everything goes by the rules.
 */
working: CountList | null, 
/**
 * The background lists that also hide past time.
 */
hides_past: Array<CountList>, block: Array<CountEntry>, allow: Array<CountEntry>, 
/**
 * Of the last 7 days, the longest first.
 */
seen: Array<CountSeen>, 
/**
 * The names of the apps that can be added by typing.
 */
apps: Array<string>, };

/**
 * The Data page of Settings (SPEC §9.7): where the database is, how big
 * it is (with its WAL file) and the app version.
 */
export type DataInfo = { db_path: string, db_bytes: number, version: string, };

/**
 * One day's strip: the full day range and its bars, clipped to the
 * requested range.
 */
export type DayStrip = { day: string, range: TimeRange, bars: Array<StripBar>, };

/**
 * One day of a longer range: its used time per state.
 */
export type DayTotals = { day: string, range: TimeRange, active_ms: number, passive_ms: number, afk_ms: number, used_ms: number, };

/**
 * `stats_days` result: one row per day of the range.
 */
export type Days = { range: TimeRange, days: Array<DayTotals>, };

/**
 * `stats_block_detail` result.
 */
export type Detail = { range: TimeRange, entries: Array<DetailEntry>, 
/**
 * Entries before the limit ("show more").
 */
total: number, };

/**
 * One `stats_block_detail` row: a page/video of a site, or a window title.
 */
export type DetailEntry = { title: string | null, 
/**
 * Normalized URL (site pages only).
 */
url: string | null, active_ms: number, passive_ms: number, afk_ms: number, used_ms: number, };

/**
 * What `stats_block_detail` asks for: what one top entry holds.
 */
export type DetailQuery = { range: RangeArg, until_ms: number | null, block: Block, key: TopKey, limit: number, };

export type EntryKind = "app" | "site" | "alias" | "private";

export const ERROR_CODES = ["invalid_argument", "module_off", "pin_required", "db", "internal"] as const;
export type ErrorCode = (typeof ERROR_CODES)[number];

export const LIVE_EVENT = "live";
export const RULE_REQUEST_EVENT = "rule-request";
export const TRACKING_EVENT = "tracking";
export const OVERLAY_EVENT = "overlay";
export const OVERLAY_CHANGED_EVENT = "overlay-changed";

export type Focus = { 
/**
 * In the order they began.
 */
sessions: Array<Run>, average_ms: number, longest_ms: number, days: Array<Count>, };

/**
 * Activity state (SPEC §4.1).
 */
export type FocusState = "active" | "passive" | "afk" | "away";

export type FoundInHistory = { match_type: MatchType, pattern: string, };

export type GameSession = { run: Run, active_ms: number, passive_ms: number, afk_ms: number, };

export type GameSessions = { sessions: Array<GameSession>, };

export type Heatmap = { 
/**
 * Average used ms: Monday first, then by hour of the clock.
 */
days: number[][], 
/**
 * The hour a day of the tracker starts at.
 */
day_start_hour: number, 
/**
 * How many days of the range had data.
 */
days_with_data: number, };

export type ItemInfo = { key: string, label: string, };

/**
 * How the widgets that are on are put on the screen.
 */
export type Layout = "combined" | "separate";

/**
 * What a rule does with what it matches, from the most private.
 */
export type Level = "ignore" | "alias" | "hidden";

/**
 * A browser's link state in Settings → Tracking (task 4.7).
 */
export type LinkState = "connected" | "no_messages" | "not_connected";

/**
 * The `live` event payload.
 */
export type Live = { 
/**
 * Stored time before this is final: query stats with `until_ms` = this.
 */
settled_ms: number, now_ms: number, 
/**
 * Live time from `settled_ms` on, per day.
 */
days: Array<LiveDay>, now: LiveNow | null, 
/**
 * Set while nothing is being recorded.
 */
trouble: Trouble | null, };

/**
 * Time in the background layers in a range, in ms (SPEC §8): shown apart,
 * never part of used time. The two may cover the same time; within one,
 * what two sources share counts once.
 */
export type LiveBackground = { 
/**
 * `bg_watch`: a window playing beside the one in front.
 */
watch_ms: number, 
/**
 * `bg_audio`: sound without such a window.
 */
audio_ms: number, };

/**
 * Live block totals (away and desktop time are in no block).
 */
export type LiveBlocks = { browser: LiveTotals, games: LiveTotals, apps: LiveTotals, };

/**
 * Live used time of one page or window title below a top entry.
 */
export type LiveChild = { block: Block, 
/**
 * The top entry it belongs to.
 */
parent: string, 
/**
 * A site's page: its normalized URL.
 */
url: string | null, 
/**
 * Without a URL: the window title, as the list shows it.
 */
title: string | null, used_ms: number, };

export type LiveDay = { day: string, range: TimeRange, summary: LiveTotals, blocks: LiveBlocks, 
/**
 * Live time in the background layers (task 5.6.1).
 */
background: LiveBackground, bars: Array<StripBar>, 
/**
 * The same time with whose it is; no titles, addresses or categories.
 */
pieces: Array<TimelinePiece>, 
/**
 * The top entries with live time, in every block.
 */
rows: Array<LiveRow>, 
/**
 * Their pages and window titles, only while the dashboard shows Detailed.
 */
children: Array<LiveChild>, };

export type LiveNow = { label: NowLabel, 
/**
 * The site with a browser in front (registrable domain, task 4.6.1).
 */
site: string | null, state: FocusState, since_ms: number, 
/**
 * Start of the shown pending time, if any.
 */
pending_since_ms: number | null, 
/**
 * The dashboard row in front (task 4.10.4): ids and domains only.
 */
row: NowRow | null, 
/**
 * The page in front (URL), only while the dashboard shows Detailed.
 */
page: string | null, 
/**
 * What plays in the background, the watched one first.
 */
playing: Array<NowPlaying>, };

/**
 * Live time of one top entry of a block.
 */
export type LiveRow = { block: Block, 
/**
 * As the UI keys top entries (`TopKey::id`).
 */
key: string, 
/**
 * Used time, pending included.
 */
used_ms: number, 
/**
 * The parts of it: tentative time counts as active here, as long as it
 * is tentative, so that a game's "played" doesn't step back.
 */
active_ms: number, afk_ms: number, 
/**
 * The row in front: it ticks.
 */
current: boolean, };

/**
 * Live time per state in ms. `pending_ms` is tentative time (it becomes
 * active, or AFK on the crossing tick); it is used time but in no state.
 */
export type LiveTotals = { active_ms: number, passive_ms: number, afk_ms: number, pending_ms: number, away_ms: number, desktop_ms: number, };

/**
 * What a rule looks at, from the most specific.
 */
export type MatchType = "url" | "domain" | "title" | "app";

/**
 * One row of the Modules page.
 */
export type ModuleInfo = { key: string, name: string, 
/**
 * What the owner chose.
 */
chosen: boolean, 
/**
 * What is running: chosen, and everything it needs is running.
 */
in_effect: boolean, 
/**
 * The name of the first need that is off; the reason the switch is
 * greyed out.
 */
blocked_by: string | null, };

/**
 * What is in front, tagged by `type`; only names, never titles. A copy of
 * `NowLabel`, because its tuple variants cannot carry a `type` tag.
 */
export type NowLabel = { "type": "app", name: string, } | { "type": "alias", name: string, } | { "type": "private" } | { "type": "desktop" } | { "type": "away", reason: AwayReason, };

/**
 * Something that plays beside the window in front, privacy-filtered.
 */
export type NowPlaying = { 
/**
 * A video that can be seen, else sound only.
 */
watched: boolean, label: NowLabel, 
/**
 * A browser's tab: its registrable domain.
 */
site: string | null, };

/**
 * A dashboard row: its block and its key as the UI keys top entries.
 */
export type NowRow = { block: Block, key: string, };

/**
 * One category in widget D.
 */
export type OverlayCategory = { name: string, color: string | null, ms: number, share: number, };

/**
 * The `overlay` event payload for one window.
 */
export type OverlayPayload = { opacity: number, move_mode: boolean, 
/**
 * Panels hug this side of the window (the corner's side).
 */
align_right: boolean, align_bottom: boolean, 
/**
 * Durations with seconds (task 4.7.2).
 */
show_seconds: boolean, 
/**
 * The narrowest and widest panel in logical px; the window is as wide
 * as the widest. They become CSS variables (task R.18.2).
 */
panel_min: number, panel_max: number, 
/**
 * Gap between stacked panels, and in Move mode how far the panels sit
 * inside the dashed frame and how tall the Done / Cancel bar is (with
 * its gap), in logical px. All become CSS variables.
 */
stack_gap: number, move_inset: number, move_bar: number, widgets: Array<WidgetPayload>, };

/**
 * A corner preset or a position saved by Move mode: the top-left offset in
 * physical px from the work area of the monitor named `monitor`.
 */
export type OverlayPosition = { "type": "corner", corner: Corner, } | { "type": "custom", monitor: string, x: number, y: number, };

export type OverlaySettings = { enabled: boolean, visible: boolean, 
/**
 * Canonical form, e.g. `Ctrl+Shift+O` (see [`parse_hotkey`]).
 */
hotkey: string, layout: Layout, 
/**
 * The Combined panel's position.
 */
position: OverlayPosition, widgets: Widgets, 
/**
 * 30–100 (%).
 */
opacity: number, auto_hide: AutoHide, session_rule: SessionRule, 
/**
 * 1–30 (min), for [`SessionRule::Keep`].
 */
session_keep_min: number, 
/**
 * Durations with seconds (task 4.7.2).
 */
show_seconds: boolean, };

/**
 * The settings and status for Settings.
 */
export type OverlayStatus = { settings: OverlaySettings, 
/**
 * What "Reset" goes back to.
 */
defaults: OverlaySettings, 
/**
 * The widgets of the table, for the Widgets card.
 */
widgets: Array<WidgetInfo>, 
/**
 * "Ctrl+Shift+O is in use by another app", or `None`.
 */
hotkey_error: string | null, move_mode: boolean, };

/**
 * The signals that keep an app passive (`apps.passive_signals`, SPEC §4.2).
 */
export type PassiveSignals = { sound: boolean, video: boolean, fullscreen: boolean, mic: boolean, };

/**
 * What the UI needs to know about the PIN.
 */
export type PinStatus = { has_pin: boolean, 
/**
 * Protected things are open: unlocked, or there is no PIN.
 */
unlocked: boolean, 
/**
 * No PIN is looked at before this (epoch ms), after too many wrong ones.
 */
locked_until_ms: number | null, detailed_requires_pin: boolean, };

export type Played = { stretches: Array<PlayedRow>, sources: Array<PlayedRow>, };

/**
 * One stretch of a day, or one source over a longer range.
 */
export type PlayedRow = { 
/**
 * A visible video; else sound only.
 */
watching: boolean, name: string, title: string | null, ms: number, 
/**
 * Of a stretch of a day; else 0.
 */
start_ms: number, end_ms: number, 
/**
 * Of a source of a longer range; else 0.
 */
days: number, 
/**
 * A stretch that is still playing.
 */
playing: boolean, };

/**
 * The privacy screen.
 */
export type PrivacyPage = { 
/**
 * The rules are not given: the PIN is needed.
 */
locked: boolean, rules: Array<PrivacyRule>, aliases: Array<Alias>, };

export type PrivacyRule = { id: number, match_type: MatchType, pattern: string, level: Level, alias: string | null, record_duration: boolean, 
/**
 * Of an alias rule; none: made before there was the choice.
 */
keep_name: boolean | null, };

/**
 * `stats_rail` result: the day rail of the Ledger layout.
 */
export type Rail = { range: TimeRange, stretches: Array<Stretch>, background: Array<BackgroundSpan>, };

/**
 * What one stretch of the rail held of one owner.
 */
export type RailItem = { 
/**
 * As `TopEntry.id`.
 */
id: string, key: TopKey, 
/**
 * `None` for private time and no site.
 */
name: string | null, used_ms: number, };

/**
 * A stats range (SPEC §9.9): explicit `{from_ms, to_ms}`; the day, week or
 * month containing a `DayKey` (`"YYYY-MM-DD"`); or the user's own period from
 * its first to its last day (Custom, SPEC §9.1). Resolved in the local
 * time zone with `day_start_hour` (SPEC §5.2).
 */
export type RangeArg = { "kind": "ms", from_ms: number, to_ms: number, } | { "kind": "day", day: string, } | { "kind": "week", day: string, } | { "kind": "month", day: string, } | { "kind": "days", first: string, last: string, };

export type Report = { 
/**
 * The Monday.
 */
week: string, start_ms: number, end_ms: number, 
/**
 * There is data before this week.
 */
older: boolean, 
/**
 * A later week is finished.
 */
newer: boolean, totals: ReportTotals, before: ReportTotals, days: Array<ReportDay>, focus: ReportFocus | null, 
/**
 * None with the categories module off.
 */
categories: ReportCategories | null, 
/**
 * Of the detailed version only.
 */
detail: ReportDetail | null, };

export type ReportBlock = { 
/**
 * `browser`, `apps` or `games`.
 */
block: string, 
/**
 * The top 10, by used time.
 */
entries: Array<ReportRow>, };

export type ReportCategories = { 
/**
 * The top categories, Uncategorized and Private time, the longest first.
 */
categories: Array<ReportRow>, 
/**
 * The five productivity levels, "Focus work" first.
 */
levels: Array<ReportRow>, 
/**
 * Each day's time per level.
 */
level_days: number[][], };

export type ReportDay = { day: string, used_ms: number, };

export type ReportDetail = { blocks: Array<ReportBlock>, sessions: Array<ReportSession>, 
/**
 * Average used ms: Monday first, then by hour of the clock.
 */
heat: number[][], 
/**
 * Changes of app or site on each day.
 */
switches: number[], };

/**
 * The longest focus session of the week.
 */
export type ReportFocus = { start_ms: number, end_ms: number, name: string, };

/**
 * Something over the week and over the week before.
 */
export type ReportRow = { name: string, 
/**
 * Of a category.
 */
color: string | null, ms: number, before_ms: number, 
/**
 * What a row of a block names, for its badge; none for a category.
 */
kind: RowKind | null, };

export type ReportSession = { name: string, start_ms: number, end_ms: number, time: ReportTotals, };

export type ReportTotals = { used_ms: number, active_ms: number, passive_ms: number, afk_ms: number, };

/**
 * What a row of a block is. A site's name is its domain.
 */
export type RowKind = "app" | "site" | "private" | "no_site";

export type RuleInput = { match_type: MatchType, pattern: string, level: Level, alias: string | null, record_duration: boolean, 
/**
 * Of a new alias rule; an edit leaves what was chosen.
 */
keep_name: boolean | null, };

/**
 * A rule window the dashboard is asked to open ("Hide this site").
 */
export type RuleRequest = { 
/**
 * The rule the site is under already, to edit instead of adding one.
 */
rule_id: number | null, 
/**
 * The pattern of a new site rule.
 */
pattern: string, };

/**
 * Something done for a while.
 */
export type Run = { start_ms: number, end_ms: number, name: string, 
/**
 * The color of the category it is named after, if it is one.
 */
color: string | null, };

/**
 * When the overlay's session clock restarts (task 3.12.1).
 */
export type SessionRule = "restart" | "keep";

/**
 * The settings the UI reads and writes, by key.
 */
export type Settings = {
"day_start_hour": number,
"dashboard.show_seconds": boolean,
"dashboard.one_row": string[],
"dashboard.hidden": string[],
"dashboard.order": string[],
"dashboard.block_number": string,
"dashboard.strip_span": string,
"dashboard.strip_height": string,
"ui.layout": string,
"ui.calm": boolean,
"ui.motion": string,
"ui.theme": string,
"ui.time_format": string,
"ui.open_kind": string,
"ui.block_levels": { [name: string]: string },
"afk.default_s": number,
"afk.browser_s": number,
"afk.game_s": number,
"afk.passive_cap_h": number,
"afk.trust_synthetic": boolean,
"popup.show_seconds": boolean,
"report.notify": boolean,
"privacy.incognito": string,
};

export type SiteToday = { domain: string, today_ms: number, };

/**
 * A stretch of the day: what it held, most used first.
 */
export type Stretch = { start_ms: number, end_ms: number, items: Array<RailItem>, };

/**
 * One strip bar `[start_ms, end_ms)` in UTC epoch ms.
 */
export type StripBar = { start_ms: number, end_ms: number, state: StripState, };

/**
 * What a strip bar shows (SPEC §9.2 day strip).
 */
export type StripState = "active" | "passive" | "afk" | "away" | "desktop" | "pending";

/**
 * `stats_strips` result: one strip per day overlapping the range.
 */
export type Strips = { range: TimeRange, days: Array<DayStrip>, };

/**
 * `stats_summary` result: `main`-layer totals per state in ms.
 */
export type Summary = { range: TimeRange, active_ms: number, passive_ms: number, afk_ms: number, away_ms: number, 
/**
 * Non-away time without an app (desktop, shell, minimized windows);
 * not in the states above, nor in used time.
 */
desktop_ms: number, 
/**
 * Used time (SPEC §8): active + passive + AFK.
 */
used_ms: number, };

export type Switches = { total: number, 
/**
 * Per hour of used time.
 */
per_hour: number, 
/**
 * By hour of a day, or by day of a longer range.
 */
by: Array<Count>, };

/**
 * A half-open UTC range `[from_ms, to_ms)` in epoch ms.
 */
export type TimeRange = { from_ms: number, to_ms: number, };

export type Timeline = { range: TimeRange, pieces: Array<TimelinePiece>, };

export type TimelineKind = "app" | "site" | "alias" | "private" | "nobody";

export type TimelineLayer = "main" | "bg_watch" | "bg_audio";

export type TimelinePiece = { start_ms: number, end_ms: number, layer: TimelineLayer, state: StripState, kind: TimelineKind, name: string, 
/**
 * The exe or the domain; empty for the other kinds.
 */
value: string, title: string | null, url: string | null, 
/**
 * `null` with the categories module off, and for time without names.
 */
category: number | null, level: number | null, };

/**
 * One block's time per state in ms.
 */
export type Times = { 
/**
 * Active ("played" for games).
 */
active_ms: number, passive_ms: number, afk_ms: number, 
/**
 * Used time: active + passive + AFK ("open" for games).
 */
used_ms: number, };

/**
 * Today's time per state (all apps).
 */
export type TodayStates = { active_ms: number, passive_ms: number, afk_ms: number, pending_ms: number, };

/**
 * `stats_top` result.
 */
export type Top = { range: TimeRange, entries: Array<TopEntry>, 
/**
 * Entries before the limit ("+ N more" = `total - entries.length`).
 */
total: number, };

/**
 * One `stats_top` row.
 */
export type TopEntry = { 
/**
 * The row's id (`app:3`, `site:youtube.com`), the same as in the live
 * rows. Made only in Rust.
 */
id: string, key: TopKey, name: string | null, exe_name: string | null, active_ms: number, passive_ms: number, afk_ms: number, 
/**
 * Used time: active + passive + AFK.
 */
used_ms: number, };

/**
 * What a top entry groups, tagged by `type` (also the key the UI sends to
 * `stats_block_detail`).
 */
export type TopKey = { "type": "app", id: number, } | { "type": "alias", id: number, } | { "type": "private" } | { "type": "site", domain: string, } | { "type": "no_site" };

/**
 * What `stats_top` asks for: the entries of a block in a range, up to
 * `until_ms` if given.
 */
export type TopQuery = { range: RangeArg, until_ms: number | null, block: Block, limit: number, };

/**
 * `paused_until_ms` is `null` for a pause until resumed.
 */
export type TrackingStatus = { paused: boolean, paused_until_ms: number | null, };

/**
 * Why nothing is being recorded, tagged by `type`.
 */
export type Trouble = { "type": "write_failed" } | { "type": "clock_behind", until_ms: number, };

/**
 * One widget: whether it is on, its items by key and (Separate layout) its
 * own position.
 */
export type Widget = { on: boolean, 
/**
 * Item key → shown. A key left out counts as on.
 */
items: { [key in string]: boolean }, position: OverlayPosition, };

/**
 * One widget as the Widgets card lists it.
 */
export type WidgetInfo = { id: string, name: string, hint: string, items: Array<ItemInfo>, 
/**
 * Its module is in effect; if not, the card leaves it out.
 */
available: boolean, };

/**
 * One widget's content: the fields its items on filled in; `null` is an
 * item turned off or one that does not apply. Durations only, formatted by
 * the UI. The same shape for every widget (`core::table`); the groups are
 * only for the size of the structs, the JSON is flat.
 */
export type WidgetPayload = { id: string, 
/**
 * The keys of its items that are on (a row keeps its room when it has
 * nothing to show).
 */
on: Array<string>, 
/**
 * The panel's height in logical px: the window is sized from the same
 * number.
 */
height: number, categories: Array<OverlayCategory> | null, label: NowLabel | null, site: string | null, state: FocusState | null, session_ms: number | null, session_afk_ms: number | null, bar: TodayStates | null, 
/**
 * Today's used and AFK time.
 */
used_ms: number | null, afk_ms: number | null, app_line: AppLine | null, browser_ms: number | null, games_ms: number | null, apps_ms: number | null, };

/**
 * Today, live time included. Names only, never titles.
 */
export type WidgetToday = { used_ms: number, 
/**
 * Active, passive, AFK.
 */
state_ms: number[], 
/**
 * Browser, Apps, Games.
 */
block_ms: number[], 
/**
 * What is in front: a name, "Private time", "Desktop" or "Away".
 */
now: string | null, };

/**
 * The widgets and their order (stacking order in Combined, and at a shared
 * corner in Separate).
 */
export type Widgets = { order: Array<string>, widgets: { [key in string]: Widget }, };
