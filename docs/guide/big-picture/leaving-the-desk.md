# Example: you leave the desk

```admonish abstract title="In short"
- You stop at 14:00:00. For 3 minutes the app can't know whether you are gone.
- At 14:03:00 it decides, and changes the stored time **back to 14:00:00** into AFK.
- The rows below are real: they come from running this example through the collector.
```

## The situation

- 13:50:00: the app starts. You write a note in Notepad.
- 13:54:00: you switch to the editor.
- **14:00:00: your last key press.** You get up.
- 14:05:30: you are back and move the mouse.

The editor is an ordinary app, so its limit is 180 seconds.

## 14:00:00, the last input

| id | start | end | state | app | title |
| --- | --- | --- | --- | --- | --- |
| 1 | 13:50:00 | 13:54:00 | active | notepad.exe | todo.txt |
| 2 | 13:54:00 | 14:00:01 | active | code.exe | main.rs |

Row 2 ends at 14:00:01, because a heartbeat stands for a full second.

## 14:00:01 to 14:02:59, waiting

Each second the idle judge calculates how long you have been idle: 1 s, 2 s, … 179 s. That is under the limit, so the seconds are **active** and also **pending**.

The database is written every 10 seconds. After the write of 14:02:50:

| id | start | end | state | app | title |
| --- | --- | --- | --- | --- | --- |
| 1 | 13:50:00 | 13:54:00 | active | notepad.exe | todo.txt |
| 2 | 13:54:00 | **14:02:51** | active | code.exe | main.rs |

The dashboard already shows the pending part in a paler color, because it may still change.

## 14:03:00, the decision

Idle for 180 seconds. The limit is reached, and nothing speaks for passive: no sound, no video, no fullscreen, no call. In this one second:

1. All pending time, from 14:00:00 on, becomes AFK.
2. Row 2 is cut back to your last input.
3. A new row 3 takes the rest.

| id | start | end | state | app | title |
| --- | --- | --- | --- | --- | --- |
| 1 | 13:50:00 | 13:54:00 | active | notepad.exe | todo.txt |
| 2 | 13:54:00 | **14:00:00** | active | code.exe | main.rs |
| 3 | **14:00:00** | 14:03:01 | **afk** | code.exe | main.rs |

Cutting and adding happen in one *transaction*: either both are done or neither. So there is never a hole, and never the same second twice.

## 14:05:30, you are back

Any input ends AFK at once. Row 3 gets its final end and a new row begins:

| id | start | end | state | app | title |
| --- | --- | --- | --- | --- | --- |
| 3 | 14:00:00 | **14:05:30** | afk | code.exe | main.rs |
| 4 | 14:05:30 | 14:05:31 | active | code.exe | main.rs |

## The code that decides

`crates/tracker-engine/src/collector/state.rs`:

```rust
        let idle_ms = now_ms.saturating_sub(input_ms);
        let phase = if self.crossed {
            Phase::Idle
        } else if idle_ms < threshold_ms {
            Phase::Active
        } else {
            self.crossed = true;
            Phase::Crossing
        };
```

- `idle_ms`: now minus the last input. (`saturating_sub` is a minus that can't overflow.)
- `crossed` was set before: you are still gone, so `Idle`.
- Under the limit: `Active`.
- Otherwise this is the **first** second over it: remember that, and say `Crossing`. Only this answer starts the change of the past.

```admonish warning title="Watch out"
"AFK after 3 minutes" doesn't mean that AFK time starts after 3 minutes. It starts at the last input. The 3 minutes are only how long the app waits before it decides.
```

## Read next

- [What is stored](what-is-stored.md)
- [From the database to the screen](to-the-screen.md): how the pending part is shown
