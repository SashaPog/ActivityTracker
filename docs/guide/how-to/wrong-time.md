# Find out why a time is wrong

```admonish abstract title="In short"
- "It says AFK, but I was there." Such a case is solved in four steps.
- Look at the rows, look at the log, play it through in a test, then repair it.
- The log has no titles and no addresses, so you can read it without learning what somebody read.
- Never work on the real database, only on a copy.
```

## 1. Which rows are wrong?

Copy the data to the dev app. It must not be running:

```text
pnpm db:copy-prod
```

Open `%LOCALAPPDATA%\com.activitytracker.app.dev\tracker.db` with any program for SQLite files and ask, here for one hour:

```sql
SELECT s.id,
       datetime(s.start_ms / 1000, 'unixepoch', 'localtime') AS start,
       datetime(s.end_ms / 1000, 'unixepoch', 'localtime') AS "end",
       s.layer, s.state, a.exe_name, s.passive_reason, s.away_reason
FROM segments s LEFT JOIN apps a ON a.id = s.app_id
WHERE s.end_ms > unixepoch('2026-12-12 20:00', 'utc') * 1000
  AND s.start_ms < unixepoch('2026-12-12 21:00', 'utc') * 1000
ORDER BY s.start_ms;
```

Times are stored in milliseconds since 1970 in UTC. The query translates them.

| What you see | Look at |
| --- | --- |
| `afk`, although a film was on | `passive_reason` of the row before. Was the signal there at all? |
| `passive` with nobody there | `passive_reason`: which signal held it? 1 sound, 2 fullscreen, 4 microphone, 8 video |
| A hole between two rows | [Gaps](../features/gaps.md), or a pause |
| Browser without a site | [Sites](../features/sites.md): was the extension there? |
| Rows are right, the dashboard isn't | The mistake is in [tracker-stats](../modules/stats.md) or the user interface |

## 2. What does the log say?

It is in the same data folder: `logs\tracker.log`. Go to the minute in question.

| Line | Means |
| --- | --- |
| `idle` with `state` and `reasons` | Idle time began or changed between passive and AFK. `reasons` are the numbers from above |
| `away state changed` | Lock, sleep, sign-out, with the state before and after |
| `wall clock jumped` | Somebody or something set the clock |
| `raw input not live` | The app fell back to the weaker way to see input |
| `browser host disconnected` | The extension was gone |
| `browser message` with `t="video"` | A video started or stopped |
| `… not stored` | Writing failed. The next lines say why |

```admonish question title="Why are there no titles in it?"
A log gets sent to others, or lies around. It names programs, but of titles and addresses at most the length. With the time you find the row, and the row stays on your PC.
```

## 3. Play it through

Now write it down as a test, in `crates/tracker-engine/src/collector/tests.rs`. Say you suspect that a call in the background doesn't keep a game passive:

```rust
#[test]
fn a_call_during_a_game_is_passive() {
    let mut h = Harness::new();
    let game = window("aion2.exe", "Game");
    h.mic = true;
    h.ticks(10, Some(&game), true);
    h.ticks(120, Some(&game), false);
    assert_eq!(h.states(), [st(0, 9, "active", 0), st(9, 130, "passive", 4)]);
}
```

- `Harness` is a collector with a fake clock and a database in memory.
- `ticks(10, …, true)`: ten seconds **with** input in this window.
- `ticks(120, …, false)`: two minutes without. The limit for games is 60 s.
- `states()` reads the rows that were stored: start, end, state, reason.

More building blocks: `h.event(…)` for lock and unlock, `h.skip(3_600_000)` for an hour without heartbeats, `h.clock.jump_wall(…)` for a clock that was set, `Harness::with_modules()` with `h.tab(…)` for a browser.

```text
cargo test -p tracker-engine --lib a_call_during
```

If the test fails, you have the mistake in your hand, and it takes a second to check a repair. If it passes, the collector isn't to blame: then the signal never arrived, and you look at [tracker-win](../modules/win.md).

## 4. Repair it

1. Repair the one part that decides this ([which?](../modules/collector.md#where-a-change-belongs)). The test stays.
2. Run the recorded days:

   ```text
   cargo test -p tracker-engine --lib recorded_days
   ```

   1,000 made-up days run through the collector, and the result is compared with a file. If a day differs that has nothing to do with your case, you broke something else.

3. If days differ **because** of your repair, that is a change of behavior. `docs/QUALITY.md` says how the file is renewed, and the owner has to agree.

```admonish warning title="Watch out"
A repair only helps from now on. Rows that are already wrong stay wrong.
```

## Read next

- [The collector's ten parts](../modules/collector.md)
- [One second, step by step](../big-picture/one-second.md)
