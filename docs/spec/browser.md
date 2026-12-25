# Browser

Video, URLs, the extension and its connection to the app. Crate `tracker-browser`, `native-host`, `browser-extension`. Part of the [specification](../SPEC.md).

### 4.2.1 Video

- **Playing video → passive.** No input, and a video is playing (not paused, not ended) in a visible tab of a non-minimized window. Fullscreen is not required, a muted video counts (if it is large, see below), and the window need not be the focused one (a video on monitor 2 while the editor has the focus): the main segment stays the focused app's, in state `passive`. The threshold is the **focused** app's (180 s for most apps, whatever the browser's is); until then the time is pending and shown as active. The video's tab is recorded as `bg_watch` at once (§3.3).
- **Paused or ended, no input → normal AFK.** So for a focused browser tab the extension reports (or an incognito window it reports), fullscreen does not count: a paused fullscreen video is AFK. The tab's own `audible` still counts (music without a video). Without extension data nothing says whether a video plays, so process audio and fullscreen count as for other apps.
- **Detection** (extension, `video.js`, a content script in every page and frame): an HTML `<video>` with `!paused && !ended` and data to show, in a document whose `visibilityState` is `visible`. Chrome reports a page as hidden when its tab is in the background, its window is minimized, or its window is completely covered by others, so none of those count. Not seen: videos inside shadow DOM (e.g. Reddit's player; with sound they still count as audio in the focused tab), and picture-in-picture of a hidden tab.
- **Pages already open**: Chrome runs content scripts only in pages loaded after the extension, so the service worker also runs `video.js` (`chrome.scripting`) in every open web page when it starts (install, update, reload, browser start). The newer copy in a page replaces the older one, and reports a video that already plays. No page reload is needed. When a tab is shown or starts to play sound, the service worker also asks its `video.js` whether it runs and runs it again if nothing answers.
- The app keeps `playing: true` until `playing: false` or a disconnect (the message is not repeated), plus 5 s (as audio, §2.4), so a short gap between two videos does not split the time.
- **Silent videos must be large**, so small autoplay ads and GIF loops do not keep time passive. Silent: muted, volume 0, or no sound decoded (no sound track). Large: at least 30 % of the viewport, or at least 400,000 CSS px (about 854×480: a normal player is under 30 % of a 1440p or 4K screen). In a frame the browser window is the measure, not the frame. A video with sound counts at any size. Checked again every 5 s while a video plays. A large silent loop (e.g. a page's background video) still counts; the cap below bounds it.
- The passive cap bounds all of this: §4.2.

### 5.1 URL normalization

Implemented in `web/url.rs` (`tracker-base`).

- Lowercase the scheme and host; strip a leading `www.`; drop the fragment, any user info and default ports (80/443; other ports are kept in the URL, not in the domain).
- Drop the query string except allowlisted keys per domain (search queries are only stored at Normal level). The default allowlist, the keys that name one item:

  | Domain | Keys |
  | --- | --- |
  | `youtube.com` | `v`, `list` (`list` only without `v`: a video in a playlist is still that video) |
  | `google.com`, `bing.com`, `duckduckgo.com`, `search.brave.com` | `q` |
  | `yandex.ru`, `yandex.com` | `text` |
  | `news.ycombinator.com`, `steamcommunity.com` | `id` |
  | `facebook.com` | `v`, `story_fbid` |
  | `wikipedia.org` | `title` |
  | `twitch.tv` | none |

  Every other key is dropped, including tracking keys (`t`, `si`, `feature`, `utm_*`, `fbclid`, …).
- YouTube: one video is one URL however it is linked: `m.youtube.com` → `youtube.com`, `youtu.be/<id>` → `youtube.com/watch?v=<id>`; `/shorts/<id>` keeps its path (each short is its own URL). `music.youtube.com` stays its own host.
- `pnpm url-keys [days] [History file]` (devtools, not shipped) prints which query keys have many distinct values per domain in a copy of a Chromium history file, counts only, to find more item keys for the sites one uses (added to the list above, or per user via the `url.query_allowlist` setting).
- An allowlisted domain also covers its subdomains (`m.youtube.com` uses `youtube.com`'s keys; the longest listed suffix wins). The `url.query_allowlist` setting replaces the keys of the domains it lists.
- Non-http(s) schemes (`chrome://`, `file://`, `about:`) are stored as `site = '(browser)'`, and the URL (without query) is kept only for the browsers' own pages (`chrome:`, `edge:`, `brave:`, `opera:`, `vivaldi:`, `about:`). `file:`, `data:`, `blob:`, extension pages and the rest keep no URL.
- URLs longer than 2048 bytes are cut.
- The domain is the full host. "Registrable domain" grouping (eTLD+1) is done at query time with a small embedded public-suffix list.

## 7. Browser integration (Native Messaging)

### 7.1 Components

```
extension (service worker) ⇄ stdio ⇄ native-host.exe ⇄ named pipe ⇄ app (pipe-server thread → browser stages of the collector)
```

- **Per flavour (§0):** every name below differs between prod and dev, so both can run side by side, each with its own extension, and never see each other's data.

  | | prod | dev |
  | --- | --- | --- |
  | Host name | `com.activitytracker.host` | `com.activitytracker.host.dev` |
  | Named pipe | `\\.\pipe\activity-tracker-<user SID>` | `\\.\pipe\activity-tracker-dev-<user SID>` |
  | Extension | `browser-extension/` with the prod `key` | generated copy `browser-extension-dev/` with the dev `key`, name suffixed "DEV" |
  | Data dir (host manifest, DB, logs) | `%LOCALAPPDATA%\com.activitytracker.app\` | `%LOCALAPPDATA%\com.activitytracker.app.dev\` |

- **Host manifest** at `<data dir>\native-host.json`:
  `{ "name", "description", "path": "<abs path to native-host.exe>", "type": "stdio", "allowed_origins": ["chrome-extension://<ID of this flavour>/"] }`.
- The extension ID is fixed with a `key` in `manifest.json`; prod and dev have separate keys, so separate IDs (prod `egnhcmfflkbnaklomgapkgdhcfpghbkb`, dev `fmfgnfafdjfgjmpdknnoildfbpiigbod`; a test checks the keys give the IDs in `flavour.rs`). Only the public keys are kept: unpacked loading needs nothing else; a store release gets its key from the store. The extension has no build step: `browser-extension/` is the prod extension, and `pnpm ext:dev` writes `browser-extension-dev/` (gitignored): a copy with the dev `key`, a "DEV" name and the dev host name in `flavour.js`. `pnpm tauri dev` writes it on every start and says when it changed and has to be reloaded. The dev copy is loaded unpacked.
- **One `native-host.exe` for both flavours.** Chrome passes the caller's origin (`chrome-extension://<ID>/`) as the host's first argument; the host maps the prod or dev extension ID to that flavour's pipe and exits on any other origin.
- **Dev and prod side by side**: both extensions can be loaded in the same Chrome profile at once, and both trackers can run at once (separate DBs). Prod is loaded unpacked from the installed app's `browser-extension` folder (`%LOCALAPPDATA%\Activity Tracker\browser-extension\`, bundled with the app); dev from the repo's generated `browser-extension-dev/`. Each has its own fixed ID (`key`), connects only to its own host name, and its host manifest allows only its own ID, so the host maps it to its own pipe and tracker; the other flavour's tracker never sees its data. Dev is marked by its name "Activity Tracker DEV" and a "DEV" badge on its toolbar icon (`chrome.action.setBadgeText` when `FLAVOUR === "dev"`, white on the tokens' `--accent`; `DEV_BADGE` in `popupModel.js`, a test keeps the color equal to the tokens). When its tracker is not running, the host keeps retrying the pipe every 5 s and the extension's popup quietly shows "Tracker not running" with "Reconnects on its own"; a missing host (flavour never started) makes `connectNative` fail, the extension reads `lastError` (no console error) and reconnects with backoff 1 s → 60 s. Nothing one flavour does affects the other.
- **Firefox:** not supported; planned for after the MVP (its own manifest location and registry key, `allowed_extensions` instead of `allowed_origins`, MV2/MV3 differences). Nothing in the messages or the host is Chrome-specific apart from mapping the caller origin, which that extends.
- **Registration:** the app writes it idempotently on every start (and on Settings → "Re-register native host", command `browser_reregister`), to HKCU only (no admin): `Software\Google\Chrome\NativeMessagingHosts\<name>` (also read by Opera), `Software\Microsoft\Edge\…`, `Software\BraveSoftware\Brave-Browser\…`, `Software\Chromium\…`, `Software\Vivaldi\…`. The default value is the manifest path. A failure is logged and the app runs on without site data.
- **Host location:** `native-host.exe` ships next to the app (prod: bundled by `pnpm tauri build` via `tauri.bundle.conf.json`; dev: `pnpm tauri dev` builds it into `target/debug/`). The app copies it to `<data dir>\native-host\native-host-<content hash>.exe` and the manifest points to that copy, so a host still running in a browser never locks the file an update or rebuild replaces; older copies are deleted when no longer in use.
- **Pipe server:** `pipe_server.rs` accepts one connection per host, sends `resync` on connect, answers `hello` / `get_status` (`hub.rs`), and keeps the latest state for the collector's browser stages. The first pipe instance is created with `FILE_FLAG_FIRST_PIPE_INSTANCE`, so another process cannot own the name first.

### 7.2 Framing

- **Browser ⇄ host:** Chrome stdio: a 4-byte little-endian length followed by UTF-8 JSON. Host → browser messages are ≤ 1 MB.
- **Host ⇄ app:** the same framing over the flavour's pipe (§7.1). The pipe DACL allows only the current user SID.
- The host: reads one stdin frame and writes it to the pipe (and the reverse).
  - If the pipe is unavailable, it retries every 5 s and drops browser messages meanwhile. They describe current state, so nothing is lost after the resync.
  - It exits when stdin closes.
  - It writes no files and keeps no state. It never parses messages (browser-neutral, §0).
  - An unknown caller origin exits with code 2 before touching the pipe.
- Both pipe ends use overlapped I/O, so a read waiting on the peer never blocks a write on the same handle (Windows serializes I/O on synchronous handles).
- **The app's pipe server can stop** (R.15.4): one stop signal ends the wait for a host, every read and every write, and the server joins all its threads. A write to a host that does not read gives up after 5 s and ends that connection.
- **The Browser module** (R.15.5, `modules.browser`): off, the app has no pipe, no thread and no registry key, manifest or host copy (`registration::unregister`); the browser is an ordinary app and no tab, title or URL is used. Before the pipe closes the app sends `bye`: a new extension shows "Switched off" (an older one just sees the pipe close and shows "Tracker not running"). On again, the app registers and listens; the extension reconnects on its own.
- **The Video module** (`modules.video`, needs Browser): off, the status carries `video_off: true`; the extension tells its pages to stop (`video_stop`) and reports nothing; the app ignores a video that is reported anyway. On again, the status has no `video_off` and the extension runs `video.js` in the pages again.
- **Limits** (the data comes from outside): at most **16 hosts** at once, a further one is closed at once; a **title** is cut to 512 characters, a **URL** to 2048, a list of tabs to 256 (`ExtMessage::limited`, applied to every message before it is used).

### 7.3 Messages

All messages are JSON objects with `"t"` (type) and `"v": 1`. Types, framing and round-trip tests: `protocol.rs` in `tracker-browser`. Unknown fields are ignored; an unknown type, another version or bad JSON is dropped by the receiver (logged by length only).

Extension → app:

| `t` | Fields | When |
| --- | --- | --- |
| `hello` | `browser` (`chrome`/`edge`/`brave`/…, from `navigator.userAgentData`), `ext_version`, `incognito_allowed?` ("Allow in Incognito"; toggling it reloads the extension) | on connect |
| `tab` | `ts`, `window_id`, `tab_id`, `url`, `title`, `audible`, `genre?` (§7.6) | active tab of the focused window changed: `tabs.onActivated`, `tabs.onUpdated` (url/title/audible), `windows.onFocusChanged` |
| `focus_none` | `ts` | no window of this profile is focused (`windows.onFocusChanged(WINDOW_ID_NONE)`): another app, another profile, or an incognito window it may not see. |
| `incognito` | `ts` | an incognito window of this profile is focused (needs "Allow in Incognito"). No URL, title or ids. |
| `audible` | `tabs: [{window_id, tab_id, url, title, audible, video, genre?}]` | the tabs that can be heard (`audible`) or whose own video plays where it can be seen (`video`), §3.3; incognito tabs are left out, muted ones are not `audible`. Sent when the list changes: `tabs.onUpdated` (sound, mute, page), a `video.js` report, a closed tab, and a check every 2 s for missed events; always after `resync`. |
| `video` | `playing` (bool) | a video started or stopped playing in any visible tab of this profile (§4.2.1), and after `resync`. Never a URL, title or ids, so incognito windows report it too. |
| `keepalive` | `ts` | every 20 s (also keeps the MV3 service worker alive while the port is open) |
| `quick_add` | `req_id`, `host`, `level` (`ignore`/`alias`), `alias_name?`, `apply_past` | popup "Hide this site" |
| `get_aliases` | | popup, alias picker |
| `get_status` | `url?` | the open popup, once a second; the app answers with `status`. `url`: the active tab of the popup's own window; `status.site` is then that tab's registrable domain with its time today (none for browser pages), not the site in front, because the open popup has the focus |

App → extension:

| `t` | Fields | When |
| --- | --- | --- |
| `hello_ack` | `tracking` (bool), `paused_until?`, `private_mode`, `today_used_ms?`, `site?` (`{domain, today_ms}`), `app_version?`, `show_seconds` (popup durations with seconds) | after `hello` |
| `resync` | | app (re)connected to the host; the extension replies with a fresh `tab` and `audible` |
| `status` | same fields as `hello_ack` | when tracking status changes (popup shows it) |
| `quick_add_result` | `req_id`, `ok`, `error?` | after `quick_add` |
| `aliases` | `names: [string]` | on request `t:"get_aliases"`. Alias names only, never patterns. |

`site` in `status` is the popup's site: when the popup sends `get_status { url }`, it is that URL's registrable domain (eTLD+1) with its used time today (stored + live); without a URL (`hello_ack`, pushed `status`), the site of the privacy-filtered live sample in front, if any. Absent for browser pages, alias or private time, or while tracking is paused (a page that a rule matches shows no site). `today_used_ms` is today's used time (stored + live), as the tray tooltip. Both are built per request (DB read + collector snapshot, ≤ 500 ms wait), so a status broadcast runs on its own thread.

### 7.4 Attribution of tab to window

The app keeps `BrowserState` per connected extension instance: last `tab`, last focus event time, connected browser name. For a foreground window whose app kind is `browser`:

1. Take the extension instances whose `browser` matches the exe (`chrome.exe` → chrome, `msedge.exe` → edge, ...): one per browser profile with the extension.
2. If the window title starts with an instance's last tab title (the window title is `"<tab title> - <Browser name>"`), use that tab's URL/title (several match: the newest).
3. Else the newest instance whose last event claims the focus decides; `focus_none` means "not mine" and never decides for another profile's window: `incognito` → private (6.6); a tab < 2 s old (navigation in progress) or with the popup open (rule 5) → that tab; an older tab → rule 4.
4. **Only a reported incognito window is private**. A window that rules 2 and 3 do not explain is **not confirmed**: "No site data" **without its window title**, never private time (privacy first). The title may be an incognito page's: the `incognito` report may still be on its way (an older tab, or no tab yet, is the last report), the window may belong to a profile without the extension or be incognito with "Allow in Incognito" off (every instance reports `focus_none`), or no extension is connected at all. Settings → Tracking: "Install the extension in each Chrome profile to see its sites; turn on Allow in Incognito so private windows count as Private time." The extension reports `focus_none` only when no window of its profile is focused and no popup is open. It watches `normal`, `popup` and `devtools` windows; a focused DevTools window is sent as a `tab` with `url: devtools://devtools`, `title: DevTools` (the window title starts with it), so it counts as Browser pages. Focus events can be missed (e.g. returning to Chrome right after a reconnect), so the extension checks the focus every 2 s and sends only changes. A disconnect (extension reload) forgets the instance: not confirmed, never private.
5. **The open popup** takes the focus: Chrome reports `WINDOW_ID_NONE` and the window in front is the popup, with another title. The extension sends no `focus_none` while a popup is open (the popup keeps a port named `popup` to the background) and re-sends the tab when it opens (a `focus_none` may already have gone out) and re-checks the focus when it closes. The app keeps the instance's last tab despite a title mismatch while the popup asked for the status within the last 2.5 s. A popup in an incognito window sends `incognito`, so incognito time never gets a tab.
6. **Browser dialogs are not private**. Native dialogs of a browser (the "Load unpacked" folder picker, Save as, print) take the focus, so the extension reports `focus_none`. The sampler reads the foreground window's class with the window (the `GetClassNameW` call it already makes for the shell check, no extra call or allocation) and sets `chromium_frame` for `Chrome_WidgetWin_1` (Chromium frames, popups and bubbles; all supported browsers use it). A browser window that is not a Chromium frame (dialogs are `#32770`) is always "not confirmed" (rule 4), never private or a tab.

- Exe → browser names: `chrome.exe` → chrome/chromium, `msedge.exe` → edge, `brave.exe` → brave, `opera.exe` → opera, `vivaldi.exe` → vivaldi/chrome/chromium (Vivaldi reports itself as Chrome), `chromium.exe` → chromium/chrome.
- A tab segment stores the app (the browser), the tab title as `title_id` (without a leading notification counter such as "(170) ": `web/title.rs`; the Detailed lists also strip it from browser titles stored before), and `url_id` / `site_id` from §5.1, so every page and video is its own entry. A window that is not confirmed stores only the app. Private browsing stores the app with `private = 1`; the window title is not even written to `titles`. (The UI shows it as "Private time" for now.)
- Code: `tabs.rs` in `tracker-browser`. A steady tab is two string compares per tick (cached ids).

The extension filters nothing itself: privacy is enforced in the app, in one place. URLs, titles and genres go only through stdio and the pipe, never to the network. The extension has the permissions `tabs`, `nativeMessaging` and `scripting`, `host_permissions` for http/https pages (both only to run `video.js` in pages already open, §4.2.1), and two content scripts: `video.js` on all pages (§4.2.1), which only looks at whether a `<video>` is playing and tells the service worker yes or no, and (planned) one on YouTube watch pages for the genre (§7.6). They read the page and never fetch anything. Because of `video.js` (its content script and the host permissions) Chrome lists "Read and change all your data on all websites" for the extension.

### 7.5 Extension UI

- **Popup** (mockup `design/design-p4-popup.html`, 320 px): status *Tracking* (this site and its time today, "Today … used"), *Paused* ("Paused · 12 min left" rounded up as the tray, or "until resumed"; "Nothing is recorded") or *Tracker not running* (no port, no status, or no app message for 3 s while open). It asks the background every second (`get_status`; the app answers with `status`) and shows a pushed `status` (pause change) at once. "Hide this site" opens *Ignore* or *Alias…* and "also what is already recorded" for the tab's whole site (web pages only, not incognito) and says whether the rule was added. With private mode on the popup says so and offers nothing. Its styles use `tokens.css`, a copy of the app's tokens (a test keeps them equal); no remote fonts.
- No options page in the MVP.
