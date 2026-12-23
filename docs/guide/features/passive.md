# Passive: you watch or listen

```admonish abstract title="In short"
- No input, but something says you are there: that is *passive* instead of AFK.
- There are four signals: sound, fullscreen, microphone, playing video.
- Which ones count depends on the app, and not forever: see [the next page](passive-limits.md).
```

## The four signals

| Signal | True when | Number |
| --- | --- | --- |
| Audio | The app in front was heard in the last 5 seconds | 1 |
| Fullscreen | Its window covers the whole monitor, without a frame | 2 |
| Mic | Any app is using the microphone, as in a call | 4 |
| Video | A video plays in a browser tab that can be seen | 8 |

The number goes into the column `passive_reason`. Several signals are added: 9 is audio + video. So the database knows later *why* time was passive.

```admonish tip title="If you know Java"
It is a bit field, what you would write as an `EnumSet`. `signals & MIC` keeps only that bit, `|=` adds one.
```

## Example: a video without touching anything

A browser, so the limit is 5 minutes. The video is muted but large, so the signal is video (8) and not audio.

- 09:39:50: you open a video on YouTube.
- **09:40:00: you press play.** That was your last input.
- 09:52:00: the video ends. You have gone to make coffee.
- 09:54:00: you are back.

**After 09:44:59** the idle time is still under the limit, so all of it is active and pending:

| start | end | state | reason |
| --- | --- | --- | --- |
| 09:39:50 | 09:45:00 | active | 0 |

**At 09:45:00** the limit is reached. A video plays, so the pending time becomes passive, back to the last input:

| start | end | state | reason |
| --- | --- | --- | --- |
| 09:39:50 | **09:40:00** | active | 0 |
| **09:40:00** | 09:45:01 | **passive** | 8 |

**At 09:54:30**, half a minute after you came back:

| start | end | state | reason |
| --- | --- | --- | --- |
| 09:39:50 | 09:40:00 | active | 0 |
| 09:40:00 | **09:52:05** | passive | 8 |
| 09:52:05 | 09:54:00 | **afk** | 0 |
| 09:54:00 | 09:54:30 | active | 0 |

A video counts for 5 seconds after it stops, so that the gap before the next one doesn't split the time. Therefore 09:52:05.

<details>
<summary>How the app knows whose sound it is</summary>

Windows lists sounds by process. But Chrome plays sound in a helper process, not in the one that owns the window. So a sound belongs to the app in front if it comes from the same process, the same program file, or a process that was started by it (up to four steps up).

One exception: `explorer.exe` starts nearly everything. If it counted, an open folder window would "play" your music.

Only a level above almost zero counts. A paused player keeps its sound channel open, but it is silent. The code is in `crates/tracker-signals/src/audio.rs`.

</details>

Sound, microphone, fullscreen and video are each a [module](modules.md). A signal whose module is off is never set, and Windows isn't asked for it.

## Read next

- [When signals don't count](passive-limits.md): games, and falling asleep
- [Video in the browser](video.md): how the fourth signal is found
- [Background](background.md): sound of apps that are *not* in front
