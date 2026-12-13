# When signals don't count

```admonish abstract title="In short"
- Sound proves little in a game: it is loud with or without you.
- So each app has a *policy* that says which [signals](passive.md) count.
- And there is a cap: after 3 hours without input it is AFK, whatever plays.
```

## Each app has a policy

It says which signals count: `all`, `mic_only` or `none`.

`crates/tracker-base/src/model/app.rs`:

```rust
            PassivePolicy::All => signals,
            PassivePolicy::MicOnly => signals & (PassiveReason::MIC | PassiveReason::VIDEO),
            PassivePolicy::None => PassiveReason::NONE,
```

- `All`: every signal stays.
- `MicOnly`: only microphone and video stay. `&` keeps what is on both sides. A video counts because it plays in a browser, never in the game.
- `None`: nothing stays, so idle time is always AFK.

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

- [Kinds and rules](kinds.md): change the policy of a single app
- [Video in the browser](video.md)
