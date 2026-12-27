# What plays in the background

```admonish abstract title="In short"
- Beside the window in front, the app records what else plays.
- `bg_watch`: a video you can see. `bg_audio`: everything you only hear.
- This time is shown apart and is never part of used time.
- Every source that plays is recorded; shared time counts once in a total.
```

## On screen or sound only?

| What plays | Layer |
| --- | --- |
| A video in a browser tab that can be seen | `bg_watch` |
| A video player with sound, visible on another monitor | `bg_watch` |
| Spotify, also if its window can be seen | `bg_audio` |
| Sound from a tab or window that is covered | `bg_audio` |

The app in front never appears here. It is already on the main layer. A game never appears here either: its time is the time you play it.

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

Each is recorded. Music plays while you talk in a call: `bg_audio` gets two rows for the same minutes.

| layer | start | end | app |
| --- | --- | --- | --- |
| bg_audio | 13:00:00 | 13:10:00 | spotify.exe |
| bg_audio | 13:02:00 | 13:05:00 | discord.exe |

The total "Sound only" is 10 minutes, not 13: time that sources share counts once. Each source keeps its own time, 10 and 3 minutes. On the timeline a second row appears only for the 3 minutes they overlap.

`crates/tracker-stats/src/union.rs`:

```rust
    pub fn add(&mut self, from_ms: i64, to_ms: i64) {
        self.ms += (to_ms - from_ms.max(self.until_ms)).max(0);
        self.until_ms = self.until_ms.max(to_ms);
    }
```

The spans come in the order they begin. Only the part after the furthest end seen so far is new time.

```admonish tip title="If you know Java"
`Union` is a small mutable class with two `long` fields. `&mut self` says that the method changes them.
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
