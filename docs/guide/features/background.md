# What plays in the background

```admonish abstract title="In short"
- Beside the window in front, the app records what else plays.
- `bg_watch`: a video you can see. `bg_audio`: everything you only hear.
- This time is shown apart and is never part of used time.
- One source per layer at a time.
```

## Watching or listening?

| What plays | Layer |
| --- | --- |
| A video in a browser tab that can be seen | `bg_watch` |
| A video player with sound, visible on another monitor | `bg_watch` |
| Spotify, also if its window can be seen | `bg_audio` |
| Sound from a tab or window that is covered | `bg_audio` |

The app in front never appears here. It is already on the main layer.

## Example: music while you code

You work in the editor. Spotify plays from 13:01:00 on. At 13:01:59 you touch the keyboard for the last time and leave.

| layer | start | end | state | app |
| --- | --- | --- | --- | --- |
| main | 13:00:00 | 13:01:59 | active | code.exe |
| main | 13:01:59 | 13:10:00 | **afk** | code.exe |
| bg_audio | 13:01:00 | 13:10:00 | passive | spotify.exe |

Two things happen at once, and each has its rows. The dashboard says: 10 minutes used, and apart from that 9 minutes listening.

```admonish warning title="Watch out"
Music in the background does **not** keep you from being AFK. It plays on when you leave. Only sound of the app *in front* is a passive signal. A video you can see is the exception: see [the film on the second monitor](video.md#example-the-film-on-the-second-monitor).
```

## If several things play

One is chosen per layer, in this order:

1. what can be heard, before a silent video,
2. what was recorded the second before,
3. the first in the list.

Rule 2 is there for calm. Without it, two sources could take turns each second and leave hundreds of tiny rows.

`crates/tracker-signals/src/background.rs`:

```rust
            let rank = |b: &Beside<'_>| {
                let heard = b.reason.contains(PassiveReason::AUDIO);
                (heard, last.as_ref() == Some(&b.names))
            };
```

`rank` returns a pair of yes/no answers. Pairs are compared from left to right, so "heard" decides first, and "same as before" only in a tie.

```admonish tip title="If you know Java"
`rank` is a lambda. The pair does what `Comparator.comparing(heard).thenComparing(sameAsBefore)` would do.
```

## Can the window be seen?

A window may be behind others. The app takes its rectangle and cuts out each window that lies above it. If at least 10 % is left, it counts as seen. This is pure geometry and easy to test; it is in `crates/tracker-signals/src/cover.rs`.

The list of windows is only made while something can be heard, and at most every 2 seconds. On a quiet PC it costs nothing.

## When nothing is recorded

While you are away or paused. AFK doesn't stop the layers.

Background layers are a [module](modules.md) of their own, which needs *Sound*. Switched off, nothing new is recorded beside the window in front.

## Read next

- [The dashboard](dashboard.md): where it is shown
- [Sites](sites.md)
