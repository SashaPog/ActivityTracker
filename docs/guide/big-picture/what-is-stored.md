# What is stored

```admonish abstract title="In short"
- Everything is in one SQLite file, `tracker.db`.
- The main table is `segments`: one row per stretch of time.
- Names (apps, titles, sites, pages) are in tables of their own. A segment only holds their numbers.
```

## The tables that matter

```mermaid
erDiagram
  segments }o--o| apps : app_id
  segments }o--o| titles : title_id
  segments }o--o| urls : url_id
  segments }o--o| sites : site_id
  urls }o--|| sites : site_id
  segments {
    int start_ms
    int end_ms
    text layer
    text state
    int passive_reason
    text away_reason
  }
```

Then there is `settings`, a plain list of key and value. [Privacy rules](../features/privacy-rules.md) and their aliases have tables of their own, and `activities` holds each combination of app, site, page and title once, so that a Hidden rule can cover old time too. The tables for categories are still empty.

## An example

You watch a video for 12 minutes. Simplified, that is this row in `segments`:

| start | end | layer | state | app_id | title_id | url_id | site_id |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 09:40:00 | 09:52:00 | main | passive | 3 | 17 | 8 | 5 |

and these in the other tables:

| Table | id | Value |
| --- | --- | --- |
| `apps` | 3 | `chrome.exe`, name "Google Chrome", kind `browser` |
| `titles` | 17 | `Learn Rust - YouTube` |
| `urls` | 8 | `https://youtube.com/watch?v=abc` |
| `sites` | 5 | `youtube.com` |

```admonish question title="Why numbers instead of names?"
The same title comes back hundreds of times. Stored once, it costs a few bytes per segment instead of a whole text. Comparing two numbers is also faster than comparing two texts.
```

## Details worth knowing

- **Times** are UTC milliseconds. Your time zone is only used when something is shown, so travelling doesn't break old data.
- **A day** starts at 04:00 by default, not at midnight. Who works until 1 a.m. has that time in the right day. You can change it in the settings.
- **Addresses** are cut before they are stored: most of what follows the `?` is dropped, and only what names the page is kept, like the `v=` of a YouTube video.
- **Away** rows have no app. Nobody was there to look at one.

## Where the file is

`%LOCALAPPDATA%\com.activitytracker.app\tracker.db`, with `.dev` at the end of the folder's name for the dev version. The folder `backups\` beside it gets a copy before each upgrade.

```admonish warning title="Watch out"
Next to the file there are `tracker.db-wal` and `tracker.db-shm`. They belong to it and hold the newest data while the app runs. Never copy or delete only one of the three.
```

<details>
<summary>How the tables came to be: migrations</summary>

The tables are created by numbered SQL files in `crates/tracker-store/src/migrations/`. The database remembers the number of the last one it has seen. At start the app runs those that are missing, in order. So a database from any older version becomes a current one.

A file that was released is never edited. A change is always a new file.

</details>

## Read next

- [From the database to the screen](to-the-screen.md)
- [Privacy by design](privacy.md)
