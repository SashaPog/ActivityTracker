# tracker-signals: what the answers mean

```admonish abstract title="In short"
- Windows gives raw answers. This crate turns them into facts: "a person moved the stick", "this window can be seen".
- It calls neither Windows nor the database. Numbers go in, a decision comes out.
- So every rule in it has tests that run anywhere.
```

## What is in it

| File | Decides |
| --- | --- |
| `input.rs` | Was it a real key press, or did a program fake it? |
| `idle.rs` | How long ago was a moment that Windows counts since the PC was started? |
| `gamepad.rs` | Did a person use the controller? |
| `audio.rs` | Is this sound real, and does it belong to the window in front? |
| `cover.rs` | Can a window be seen behind the others? |
| `background.rs` | What is recorded beside the window in front? This is a [stage](engine.md) |

## Example: can the video be seen?

A video plays in a window of 1000 × 800 pixels. Your editor covers all of it except a strip of 150 pixels on the right.

```text
window:   1000 × 800 = 800,000 pixels
visible:   150 × 800 = 120,000 pixels   = 15 %
needed:                                   10 %   → it is seen
```

With a strip of 80 pixels it would be 8 %: too little to watch.

Windows can also overlap each other. So the code cuts the covering windows out, one after the other, and adds up what is left:

`crates/tracker-signals/src/cover.rs`:

```rust
    for &cover in above {
        let mut rest = Vec::with_capacity(shown.len());
        for part in shown {
            subtract(part, cover, &mut rest);
        }
        shown = rest;
        // …
    }
    let left: i64 = shown.into_iter().map(area).sum();
    whole > 0 && left * 100 >= whole * SEEN_PERCENT
```

- `above` are the windows in front of this one.
- `shown` is a list of rectangles that can still be seen. At first that is the whole window.
- `subtract` cuts one rectangle out of another. Up to four pieces remain, and they are collected in `rest`.
- At the end the areas are added. `left * 100 >= whole * 10` is "at least 10 %" without fractions.

```admonish tip title="If you know Java"
`shown.into_iter().map(area).sum()` is `shown.stream().mapToLong(this::area).sum()`. A function without `return` gives back its last line.
```

## Small numbers with a reason

| Number | In | Why |
| --- | --- | --- |
| 10 % | `cover.rs` | A sliver beside the editor isn't watched |
| 5 s | `audio.rs` | A short silence between two songs shouldn't split the time |
| 5 s | `gamepad.rs` | Asking for a controller that isn't there is slow, so it is done rarely |
| 7849 and 8689 | `gamepad.rs` | Microsoft's own values for how far a worn stick moves by itself |

## Who uses it

`tracker-win` hands it the raw answers. The shell plugs the background stage into the engine. It uses only `tracker-base`.

```admonish warning title="Watch out"
A rule that looks at the **app** ("in games, sound doesn't count") isn't here but in the engine. This crate only says whether there is a signal, not what it is worth.
```

## Read next

- [tracker-engine](engine.md): what happens with the facts
- [Passive](../features/passive.md) and [What plays in the background](../features/background.md)
- [API docs of tracker-signals](../../api/tracker_signals/index.html)
