# Gaps and clock changes

```admonish abstract title="In short"
- Sometimes heartbeats are missing. Short holes are ignored, long ones become away.
- Sometimes the clock is set. Then a new segment starts.
- Whatever happens, no second is stored twice.
```

## Holes between heartbeats

The PC may be too busy for a second, or the app may hang. The length of the hole decides:

| Hole | What happens |
| --- | --- |
| up to 3 s | Ignored, the segment goes on |
| 3 s to 60 s | The segment ends. The hole stays empty: "No data" |
| over 60 s | The hole becomes *away*, reason `unknown` |

**Example.** Steady work from 16:00:00, with a hole of 2 s at 16:10, of 10 s at 16:12 and of 90 s at 16:14:

| start | end | state |
| --- | --- | --- |
| 16:00:00 | 16:12:00 | active |
| 16:12:10 | 16:14:00 | active |
| 16:14:00 | 16:15:30 | away, unknown |
| 16:15:30 | 16:16:00 | active |

The hole of 2 s left no trace. If a lock or sleep lies in a hole, its event has already set the boundaries and this table isn't used.

```admonish question title="Why away?"
More than a minute without a sign usually means that the PC slept and the message got lost. "Somebody worked" would be a wild guess.
```

## Two clocks

The app reads two clocks in each heartbeat:

| | Wall clock | Monotonic clock |
| --- | --- | --- |
| Shows | the time of day | milliseconds since some start |
| Can be set | yes | no |
| Used for | storing | measuring |

Between two heartbeats both should move on by the same amount. If they differ by more than 5 seconds, somebody changed the time of day.

`crates/tracker-engine/src/collector/time_guard.rs`:

```rust
        if skew_ms.unsigned_abs() > CLOCK_JUMP_MS {
            return Since::ClockJump { skew_ms };
        }
```

`skew_ms` is the difference. `unsigned_abs()` drops the sign, because forward and back are handled alike.

```admonish tip title="If you know Java"
The same pair as `System.currentTimeMillis()` and `System.nanoTime()`, for the same reason.
```

## Example: one hour forward

You work from 16:00:00. At 16:10:00 somebody sets the clock to 17:10:00.

| start | end | state |
| --- | --- | --- |
| 16:00:00 | 16:10:00 | active |
| 17:10:00 | 17:15:00 | active |

You really worked 15 minutes, and 15 are stored. The hour between is "No data".

## Example: five minutes back

At 16:10:00 the clock is set to 16:05:00. The minutes from 16:05 to 16:10 now happen a second time. But they are already taken:

| start | end | state |
| --- | --- | --- |
| 16:00:00 | 16:10:00 | active |
| 16:10:00 | 16:15:00 | active |

Nothing is recorded until the clock is past 16:10:00 again. Five real minutes are lost. The dashboard and the tray say so meanwhile, and the dashboard offers **Record again now**: it removes the rows that lie ahead (after a backup) and goes on at once. That is the way out if the clock is right now and was wrong before, for example after a restart, when the app no longer knows of the jump.

```admonish question title="Why lose time on purpose?"
Otherwise a day could have more than 24 hours, and each sum would have to deal with overlapping rows. Clocks rarely go back by much. A small loss is the better deal.
```

## Example: forward, then back

The clock is set an hour ahead at 16:10, and set right again two minutes later. The two rows recorded in between were stamped by a wrong clock, so they move back to when they happened, and recording goes on at once.

This needs both jumps to be of the same size, the second within an hour of the first, and the app running all that time.

Summer time and time zones are no clock change: the app stores UTC, which doesn't know them.

## Read next

- [Pause](pause.md): a hole you want
- [What is stored](../big-picture/what-is-stored.md)
