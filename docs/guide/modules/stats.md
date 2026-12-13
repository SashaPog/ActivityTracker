# tracker-stats: adding it up

```admonish abstract title="In short"
- All questions to the database: how long, which apps, which sites, the strip of the day.
- What counts as used time is written down **once**, and every statistic uses it.
- It also adds the live time: the seconds that aren't stored yet.
- It only reads. Nothing here changes a row.
```

## What is in it

| File | Answers |
| --- | --- |
| `counted.rs` | What counts? The base of all others |
| `summary.rs` | The totals at the top: active, passive, AFK, away |
| `blocks.rs` | Browser, Games, Apps |
| `top.rs` | The most used apps and sites |
| `detail.rs` | What is inside one of them: pages, window titles |
| `strip.rs` | The bars of a day |
| `range.rs` | When does a day, week or month start and end? |
| `live.rs` | The same sums for time that isn't stored yet |
| `today.rs` | Today, stored and live together: tray, popup, overlay |

## One definition of "used"

`counted.rs` builds a piece of SQL. It makes a table `used` that exists only during the query. Each row in it is time that counts, already cut to the range you asked for.

| Column | Meaning |
| --- | --- |
| `block` | `browser`, `games` or `apps` |
| `who`, `who_id` | Whose time: an app, a site, an alias, private |
| `state`, `dur` | Active, passive or AFK, and how many ms |
| `url_id`, `title_id` | The page and the title |

The condition is its last line:

`crates/tracker-stats/src/counted.rs`:

```rust
         WHERE c.state != 'away' AND NOT c.nobody)",
```

Away time doesn't count. Time with nobody in front, the desktop, doesn't either.

A statistic then only says what it wants to group by. This is the one behind the three blocks:

`crates/tracker-stats/src/blocks.rs`:

```rust
    let sql = format!(
        "WITH {} SELECT block, {} FROM used GROUP BY block",
        used(),
        Times::SUMS,
    );
```

- `used()` and `Times::SUMS` are inserted at the two `{}`.
- `WITH used AS (…)` gives the condition a name.
- `Times::SUMS` are three sums: active, passive, AFK.

```admonish question title="Why so strict about one place?"
Before, the condition stood in several places, in different forms. A new rule, such as one that hides time, would have had to be added to each. Forget one, and two numbers on the same screen no longer fit together.
```

## Example: cut to the day

You play from 03:30 to 04:30. Your day starts at 04:00.

| Query for | `dur` |
| --- | --- |
| yesterday | 30 min (03:30–04:00) |
| today | 30 min (04:00–04:30) |

The stored row stays whole. Only the query cuts. So you can change the start of the day later, and old days are right, too.

## Fast with a long history

A question about today must not read last year. An *index*, a sorted list of where segments end, leads straight to the first row that matters. A test counts the steps SQLite takes over a made-up year. It fails if a query about today gets slower with the history.

## Who uses it

The shell's commands (dashboard) and `tracker-overlay`. It uses `tracker-base` and `tracker-store`.

```admonish warning title="Watch out"
Never write `FROM segments` in a new statistic. Start with `used()`, or your number will differ from all others. Recipe: [Add a statistics query](../how-to/add-statistic.md).
```

## Read next

- [tracker-browser](browser.md)
- [From the database to the screen](../big-picture/to-the-screen.md)
- [API docs of tracker-stats](../../api/tracker_stats/index.html)
