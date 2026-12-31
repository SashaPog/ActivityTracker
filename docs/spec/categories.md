# Categories

Being built in phase 7. Decided in the categories design session (task 7.0, Dec 17–19). Part of the [specification](../SPEC.md).

### 5.3 Categories and productivity

Two labels on every piece of used time, independent of each other:

| | Answers | Values | Shown in |
| --- | --- | --- | --- |
| **Category** | *What* was it? | A tree the user shapes: Work › Programming, Video… | The category share, overlay widget D, the weekly report |
| **Productivity** | How useful was it *to me*? | Five fixed levels | A block of its own |

The five levels, in this fixed order: **Focus work**, **Other work**, **Neutral**, **Personal**, **Distracting** (stored as 0–4). The user can rename them (settings key `categories.productivity_labels`); there are always five, in this order. Their colors are design tokens; whether the user may change them is for DS.1.

Projects, tags and saved filters are not built. Nothing here blocks them: a project would be one more column of `activity_categories` and one more action of a rule.

#### 5.3.1 Activities: a category is resolved once per activity

An **activity** is one distinct combination of what a segment names: app, site, URL and title (`activities`, §5). That table is only the key, shared with Hidden (§6.3); each module keeps its results in a table of its own. Every segment that names something points to its activity (`segments.activity_id`). Segments are many (hundreds of thousands), activities few (thousands), so:

- A category and productivity are resolved **once per activity** and stored in `activity_categories`, never in each segment.
- A changed rule recomputes `activity_categories`, not the segments.
- **History follows the current rules:** a changed rule changes old days too. Categories mean the same on every day; there are no manual fixes (5.3.4).

The title is part of the key, because rules can test it ("title contains") and Hidden rules (§6.3) use the same key. An IDE with many file names makes many activities; that is still far fewer rows than segments. The page genre (§7.6) belongs to the URL and is not part of the key: a genre that arrives or changes recomputes the activities of that URL.

Segments without names have no activity: alias segments take their **alias's category** (§6.3) and its default productivity (no alias category → Uncategorized, Neutral); private segments ("Private time") have neither and form a row of their own in the share and in the productivity block.

#### 5.3.2 Rules

A rule has **one condition** and an optional **"title contains"** (case-insensitive) that narrows it:

| Condition | Pattern | Matches |
| --- | --- | --- |
| `url_prefix` | normalized URL start | URLs that begin with it |
| `genre` | genre name (§7.6) | URLs with that genre, case-insensitive exact |
| `domain` | `youtube.com` | the domain and its subdomains; longest suffix wins |
| `title` | a word | titles that contain it, case-insensitive |
| `app` | exe name | that app |
| `app_kind` | `game` | apps of that kind (§3.1) |

Its **action** sets a category, a productivity, or both. No time or weekday conditions; ALL / ANY / NONE groups of conditions are for later.

**Which rule wins.** The matching rules are put in this order, and the first wins:

1. Higher `rank` first. Every rule has rank 0; **"Move this rule up"** in a conflict sets the rule's rank to one above the highest rank among the rules it conflicts with. There is no number to type.
2. The narrower condition: `url_prefix` (longer start first) > `genre` > `domain` (longer suffix first) > `title` > `app` > `app_kind`. At the same condition, a rule with "title contains" beats one without.
3. The lower id.

**Category** = the category of the first rule in that order that sets one; none → **Uncategorized**.
**Productivity** = the productivity of the first rule that sets one, **if it comes before or is the category's rule**; otherwise the category's default; Uncategorized → Neutral. So a broad rule ("`chrome.exe` → Distracting") does not override a narrower category rule ("`github.com` → Programming", default Focus work), and a narrow one does ("`youtube.com/@mitocw` → Focus work" on top of "`youtube.com` → Video").

The result names the winning rule and all other rules that matched.

**The system rule** "app kind = game → Games" is a seed rule like the others (condition `app_kind`, the weakest). The user can change its target or turn it off; any rule of theirs that matches beats it.

#### 5.3.3 When it runs

| Moment | What happens |
| --- | --- |
| A new activity is written | It is resolved the next time categories are read (a card, the overlay, the report), from the stored names. So only what the privacy gate stored is ever looked at, and the collector knows nothing of categories. |
| The app starts, the module is switched on, an app's kind changes | Every activity is resolved again, in the background; only changed rows are written. |
| A rule is saved, changed, moved or deleted | **Preview first:** computed in memory, nothing written: which activities move, old → new, in hours, over all history. On save, `activity_categories` is recomputed in the background, in batches. **Undo** restores the rule set before the change and recomputes; the last 20 rule sets are kept (`category_rule_undo`). Deleting a category empties them: an older set may name it. |
| A genre arrives or changes | The activities of that URL are recomputed. |
| The categories module is off | Nothing is resolved; new activities get no row in `activity_categories`. Switched on again, every activity without a row is resolved. |

**Time budget** (owner PC, written into `docs/PERF.md` by 7.1.3): recomputing 50,000 activities against 200 rules takes under 1 s; the preview the same; each write transaction under 50 ms, so the collector is never blocked longer. The segments are not touched.

#### 5.3.4 No manual fixes

There is no way to set the category of single segments by hand (owner, Dec 19: not needed for now; an idea in `docs/IDEAS.md`). Categories come only from rules and aliases, so the same activity has the same category on every day. To change one thing, the user makes a narrower rule (§5.3.2), for example from the timeline (§9.3).

#### 5.3.5 Deleting a category

There is no archive (owner, Dec 19: categories stay light). To rework the tree, the user makes new categories and moves time into them, or deletes old ones.

- **Delete** asks one thing, where the time goes: **to another category** (its rules and the aliases that use it are pointed there) or **without category** (its rules lose their category: a rule that also sets a productivity keeps it, the others are deleted; aliases that use it get none; the remaining rules decide that time again). The preview of §5.3.3 shows the change in hours first. Deleting cannot be undone.
- Its children move one level up, to its parent (or become roots).

#### 5.3.6 Uncategorized

Activities with no category are listed by their time, most first (§9.5), grouped as the user thinks of them: by app, and for browsers by site, each opening to its pages or titles. Assigning an entry makes the rule that dragging it would make (§9.5). There is no "leave without category" mark: an item stays in the list until a rule gives it a category.

#### 5.3.7 What is counted

The category share and the productivity block count **used time** of the `main` layer (§8), from the one definition of counted time, as the dashboard totals do: they always add up to 100 %. Background layers have categories too (same activities), but they are shown in their own blocks, never added to the share. Hidden activities keep their category; without the PIN their names show as the cover name (§6.3).

#### 5.3.8 Seed data

Every database gets these on the migration of 7.1.1 (the tables are empty in every release before it). The user can change or remove all of them.

| Category | Children | Default productivity |
| --- | --- | --- |
| Work | | Other work |
| ↳ | Programming | Focus work |
| ↳ | Office | Other work |
| Communication | | Neutral |
| Learning | | Other work |
| Entertainment | | Distracting |
| ↳ | Video, Social | Distracting |
| ↳ | Music | Personal |
| Games | | Personal |
| System | | Neutral |

Seed rules: `code.exe`, `devenv.exe`, `idea64.exe` → Programming; `youtube.com`, `twitch.tv` → Video; `reddit.com`, `x.com` → Social; `discord.exe`, `slack.exe`, `teams.exe` → Communication; `steam.exe` → Games; app kind `game` → Games; with 7.10: genre `Music` → Music.

### 7.6 Page genre (YouTube, switched off)

**Switched off** (owner, Dec 26): in the owner's check no genre reached the database; tabs open before the extension was loaded never got the scripts (task P.6). The extension no longer runs the two YouTube scripts, a rule can't be made for a genre, and the seeded Music rule is gone (migration 008). The rest below stays as built until the owner decides (P.6).

The genre YouTube gives a video (its category: "Music", "Gaming", "Education", …) lets category rules tell music apart from other videos on the same site.

- **Source.** A content script on `https://www.youtube.com/*` and `https://m.youtube.com/*`. The isolated-world script cannot see page variables, so a small `"world": "MAIN"` script reads the player data (`microformat.playerMicroformatRenderer.category`, from the player's current response) and passes `{video_id, genre}` to it with `window.postMessage`. It re-reads after YouTube's in-page navigation (`yt-navigate-finish`). The genre is accepted only when `video_id` equals the tab URL's `v`, so a genre from the previous video is never sent. *These are YouTube internals: they have to be checked on the live site first, and a missing value simply means no genre.*
- **Flow.** The content script sends `{video_id, genre}` to the service worker (`runtime.sendMessage`), which keeps it per tab and adds `genre` to `tab` and `audible` messages for that tab while its URL's `v` matches. A genre that arrives after the `tab` message triggers a fresh `tab` (or `audible`) message.
- **Validation.** In the app, the genre is trimmed and dropped if empty or longer than 64 characters.
- **Storage.** The genre belongs to the video, not to the visit: it is stored on the normalized URL (`urls.genre_id`, latest value wins), not in the segment or activity key. A genre that arrives a moment late does not split the segment; it recomputes the category of that URL's activities (§5.3.3).
- **Category rules.** Condition `genre`, pattern = genre name, case-insensitive exact match, applied only when the URL has a genre. The order is in §5.3.2.
- **Language.** If YouTube reports localized category names, rules match whatever text is stored.

### 9.5 Categories screen

Three parts (owner, Dec 22 and 29): **Overview** (opens first) shows where the time went; **Productivity** shows it by level; **Edit** holds the tree, the rules and Uncategorized.

- **Productivity:** the same range as the overview. A card per level with its time and share; the chosen level lists the apps and sites with time at it, each with its category and that time (a rule may give an entry its own level, so one category can show at several).
- **Overview:** follows the same range picker as the dashboard (§9.1). A card per top-level category with its time (children included), share and top three entries, plus Uncategorized and Private time. The chosen card shows what is inside, by child category: each app or site with its time, its pages, and **the rule that put it there** (a click edits it). "Move…" opens the rule dialog for that entry: its own rule if it has one, else a new one. "Add an app or site" opens a new rule for this category. For ranges of two days or more, also the category's time per day.
- **How it reads** (owner, Dec 26): a line under the header says that a category is a folder and a rule decides what goes into it. Under the chosen card each category of it has a framed section with its color and own time, a sub-category without time too; a section folds. **One rule dialog** ("Add rule"; "Move…" and the timeline open it filled in): "When it is…", "Count it as…", the rule as a sentence, the time of the entry in the chosen period when opened from it, and what would match and move **over all days**. **Uncategorized** lists apps and sites apart, with a search.
- **Long lists** (owner, Dec 28): a category and each of its sub-categories say how many apps, games, sites and aliases they hold, show the five with the most time, and open the rest in a window with a tab per kind (only those it has) and a search. Rules are filtered by text, "When" and category, Uncategorized by text, kind and least time; both say how many are shown (10 at first, up to all). In Privacy the rules, the aliases and the apps never recorded show five, the rest in a window with a search (the rules also by level).
- **Search in the rule dialog:** the user need not know an exe name or a rule type. Typing "tel" lists the recorded apps and sites that match by name, exe, address or page title, at most 8: first those whose own name, exe or domain matches, then those with a matching page or window title, each group with the most time first; a row of the second group says under its name "Found in: …" with that title or address (owner, Dec 31), with their time and present category; a site is one row that opens to its pages. A pick fills in the condition and the pattern (app → `app`, site → `domain`, page → `url_prefix`). Something not recorded yet can be used as typed. Only the local history is searched; there is no built-in list of apps or sites, and no category is proposed. Hidden names (§6.3) are not found without the PIN. The dialog also shows what the pattern covers now. A new rule with the same condition, pattern and title as an old one replaces it.
- **Tree:** each row shows its level and its time this week; "⋯" adds inside, edits or deletes. Add, rename, move (drag), color, default productivity; delete, with the dialog of §5.3.5. The five productivity levels can be renamed here.
- **Rules:** a list, the newest first, with condition, pattern, "title contains", action; an editor. Where rules conflict, the winner says what it wins over and the loser what it loses to, with "Move this rule up"; one rule is named, more are counted and listed on hover or focus. The rank itself is not shown (7.12.9; owner, Dec 29). (A test box was removed in 7.12.8; owner, Dec 29.)
- **Preview before saving** (old → new, in hours) and **Undo** after it (§5.3.3); "Undo last change" first says when the change was made and which rules go, come back or are set back (owner, Dec 28), with a progress indicator while the table is recomputed.
- **Uncategorized:** activities without a category, most time first; assign one or several at once (each assignment makes a rule, as dragging does).
- **Drag and drop** of an app, a site or a page from a list onto a category makes a rule: an app → `app`; a site → `domain` (with its subdomains); a page → `url_prefix` of the exact URL. A short dialog after the drop shows the rule and lets the user change it before saving.
