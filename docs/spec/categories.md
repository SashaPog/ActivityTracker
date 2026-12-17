# Categories

Planned; nothing of this is built. The tables exist since migration 001. Part of the [specification](../SPEC.md).

### 5.3 Category resolution (planned)

Resolution happens at write time; precedence:

1. `category_manual` (user fix).
2. Alias's category (alias segments).
3. Rules by specificity: `url_prefix` > `genre` (the URL's genre, §7.6) > `domain` (longest suffix wins) > `title` > `app`.
4. NULL (shown as "Uncategorized").

Ties are broken by `priority` desc, then lower id.

When rules change, a background job recomputes `category_id` for all segments with `category_manual = 0 AND alias_id IS NULL`, in batches of 5,000 rows per transaction.

Seed categories:

| Root | Children | Rating |
| --- | --- | --- |
| Work | Programming, Office, Project X | productive |
| Communication | | neutral |
| Learning | | productive |
| Entertainment | Video, Social, Music | wasting |
| Games | | wasting |
| System | | neutral |

Seed rules: `code.exe`, `devenv.exe`, `idea64.exe` → Programming; `youtube.com`, `twitch.tv` → Video; `reddit.com`, `x.com` → Social; `discord.exe`, `slack.exe`, `teams.exe` → Communication; `steam.exe` → Games; genre `Music` → Music. Users can edit or remove all of them.

**Open:** categories must be deeply customizable: the user's own categories and sub-categories, dragging apps, sites and pages into a category (which creates a rule), possibly tags alongside the one category, and custom groups. A design session decides the options before categories are built. Until then this section describes the planned baseline only. The owner's decisions so far (Dec 17), which change this baseline (a category per activity instead of per segment, productivity apart from the category), and the redrafted tasks are under task 7.0 in `docs/TASKS.md`.

### 7.6 Page genre (YouTube, planned)

The genre YouTube gives a video (its category: "Music", "Gaming", "Education", …) lets category rules tell music apart from other videos on the same site.

- **Source.** A content script on `https://www.youtube.com/*` and `https://m.youtube.com/*`. The isolated-world script cannot see page variables, so a small `"world": "MAIN"` script reads the player data (`microformat.playerMicroformatRenderer.category`, from the player's current response) and passes `{video_id, genre}` to it with `window.postMessage`. It re-reads after YouTube's in-page navigation (`yt-navigate-finish`). The genre is accepted only when `video_id` equals the tab URL's `v`, so a genre from the previous video is never sent. *These are YouTube internals: they have to be checked on the live site first, and a missing value simply means no genre.*
- **Flow.** The content script sends `{video_id, genre}` to the service worker (`runtime.sendMessage`), which keeps it per tab and adds `genre` to `tab` and `audible` messages for that tab while its URL's `v` matches. A genre that arrives after the `tab` message triggers a fresh `tab` (or `audible`) message.
- **Validation.** In the app, the genre is trimmed and dropped if empty or longer than 64 characters.
- **Storage.** The genre belongs to the video, not to the visit: it is stored on the normalized URL (`urls.genre_id`, latest value wins), not in the segment key. A genre that arrives a moment late does not split the segment. The open segment's category is resolved again when it is flushed, so it picks the genre up.
- **Category rules.** Match type `genre`, pattern = genre name, case-insensitive exact match, applied only when the URL has a genre. The precedence is in §5.3.
- **Language.** If YouTube reports localized category names, rules match whatever text is stored. The rule test box (§9.5) shows a URL's stored genre, so users can see the exact text.

### 9.5 Categories screen (planned)

- Tree editor: add, rename, move (drag), color, rating.
- Rule list per category with match type and pattern, a test box ("youtube.com/watch?v=…" → which rule wins, with the URL's stored genre if any) and a "re-apply to history" progress indicator.
- **Open:** drag and drop of apps / sites / pages from lists onto a category (creates a rule), own sub-categories, tags and custom groups; see §5.3.
