# When signals don't count

```admonish abstract title="In short"
- Sound proves little in a game: it is loud with or without you.
- So each app has its own ticks: which [signals](passive.md) count for it.
- And there is a cap: after 3 hours without input it is AFK, whatever plays.
```

## Each app has its ticks

Any of sound, video, fullscreen and microphone. You choose them in *Settings → Passive → Apps and games*.

`crates/tracker-base/src/model/app.rs`:

```rust
            AppKind::App | AppKind::System | AppKind::Browser => PassiveReason::ALL,
            AppKind::Game => PassiveReason(PassiveReason::MIC.0 | PassiveReason::VIDEO.0),
```

- Most apps start with all four ticked.
- A game starts with microphone and video: its own sound and fullscreen prove nothing.
- Nothing ticked: idle time is always AFK.

A call counts only for the app that holds it, and for a game wherever it is held.

## Example: a game

It is fullscreen and loud, with or without you. Last input at 20:30:00, and at 20:40:00 a voice call begins:

| start | end | state | why |
| --- | --- | --- | --- |
| 20:00:00 | 20:30:00 | active | |
| 20:30:00 | 20:40:00 | afk | sound and fullscreen don't count here |
| 20:40:00 | 20:50:00 | passive | the microphone does |

## Example: you fall asleep

You start a film at 19:00:00 and fall asleep. Videos go on all night. Once the last input is **more than 3 hours** ago, no signal counts any more:

| start | end | state |
| --- | --- | --- |
| 19:00:00 | 22:00:01 | passive |
| 22:00:01 | 23:30:00 | afk |

The 3 hours can be set from 1 to 24 in *Settings → Tracking*. What was passive before the cap stays passive.

```admonish question title="Why a cap at all?"
No signal can tell whether you watch or sleep. Without a limit, one night would add 8 hours of "watching".
```

## Read next

- [Kinds and rules](kinds.md): change the ticks of a single app
- [Video in the browser](video.md)
