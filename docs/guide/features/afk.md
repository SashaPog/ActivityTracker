# AFK: are you still there?

```admonish abstract title="In short"
- No input for longer than a limit, and nothing plays: the time is AFK.
- The limit depends on the app: 3 minutes, 5 for browsers, 1 for games.
- AFK starts at the **last input**, not when the limit is reached.
- Any input ends it at once.
```

## What you see

The dashboard counts AFK as part of *used time*, but shows it apart: "2 h 10 min, 15 min of it AFK". On the day strip it has its own color.

## How it works

Each second the *idle judge* does this:

1. Take the last input: mouse, keyboard or gamepad, whichever was later.
2. Idle time = now minus last input.
3. Ask for the rules of the app in front: its limit, and which signals count.
4. Under the limit: **active**, and pending.
5. Over the limit: **passive** if a signal counts, otherwise **AFK**.

```mermaid
flowchart TD
  A["Idle time"] --> B{"Under the limit?"}
  B -- yes --> C["Active, pending"]
  B -- no --> D{"Does a signal count?"}
  D -- yes --> E["Passive"]
  D -- no --> F["AFK"]
```

The worked example with all database rows is in the big picture: [you leave the desk](../big-picture/leaving-the-desk.md). Here is a trickier one.

## Example: another window comes to the front

You stop at 14:00:00 in the editor. At 14:01:00 Notepad comes to the front by itself. Nobody touches anything.

At 14:03:00 the limit is reached. The pending time covers **two** apps, and each gets its own part:

| start | end | state | app |
| --- | --- | --- | --- |
| 14:00:00 | 14:01:00 | afk | code.exe |
| 14:01:00 | 14:04:00 | afk | notepad.exe |

So pending time isn't one block but a list of runs, each with its app and title.

## The code

`crates/tracker-engine/src/collector/idle_judge.rs`:

```rust
            state: match eval.phase {
                Phase::Active => State::Active,
                Phase::Crossing | Phase::Idle => idle_state(signal),
            },
```

- `eval.phase` says how the idle time compares with the limit.
- `|` means "or": the first second over the limit and all later ones are treated alike.
- `idle_state(signal)` answers `Passive` if any signal is left, and `Afk` if none is.

```admonish warning title="Watch out"
Once you are idle, only input ends it. Say you are AFK in a game (1 minute) and the browser (5 minutes) comes to the front by itself. Idle time is still under the browser's limit, but that doesn't make you active again.
```

```admonish question title="Why different limits?"
You read a page for minutes without touching anything. In a game, a minute without input nearly always means that you left.
```

## Read next

- [Kinds and rules](kinds.md): where the limit comes from
- [Passive](passive.md): the signals
