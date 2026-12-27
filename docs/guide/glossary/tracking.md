# Words of tracking

```admonish abstract title="In short"
- The words that the app, the spec and the code use for time and activity.
- In alphabetical order. The search (key <kbd>S</kbd>) finds them too.
- Words of programming are on [the next page](code.md).
```

## A to F

| Word | Meaning |
| --- | --- |
| **Active** | State: there was input a short while ago. |
| **AFK** | "Away from keyboard". State: no input for longer than the limit, and no passive signal. |
| **AFK threshold** | How long without input until the app decides: 3 minutes for apps, 5 for browsers, 1 for games. Can be changed per app. |
| **Away** | State: the PC is locked, asleep, off, or the user was switched. Not part of used time. |
| **Background layer** | What plays beside the window in front: `bg_watch` for a visible video, `bg_audio` for sound. Never part of used time. |
| **Block** | A part of the dashboard: Browser, Games or Apps. Each second of used time is in exactly one. |
| **Crossing** | The one heartbeat at which the AFK threshold is reached. Then the pending time is decided. |
| **Day start** | The hour at which a new day begins, 4 a.m. by default. |
| **Desktop time** | Nothing is in front: the desktop, the taskbar, a minimized window. Shown apart, not part of used time. |

## G to P

| Word | Meaning |
| --- | --- |
| **Gap** | A hole between two heartbeats. Up to 3 seconds it is ignored, above that the segment ends, and above 60 seconds it becomes away. |
| **Heartbeat** | One observation of the PC, once a second. |
| **Kind** | What an app is: `app`, `browser`, `game` or `system`. It sets the threshold, the first ticks and the block. |
| **Layer** | The track a segment belongs to: `main`, `bg_watch` or `bg_audio`. |
| **Live time** | Time that is not settled yet and comes from memory instead of the database. |
| **Passive** | State: no input, but a passive signal. |
| **Passive cap** | After 3 hours without input, time is AFK whatever plays. For the film you fell asleep to. |
| **Passive signals** | What keeps an app passive: your ticks of sound, video, fullscreen and microphone. A game starts with microphone and video, because it always makes sound. |
| **Passive signal** | A sign that you are there without input: sound, fullscreen, microphone in use, or a playing video. |
| **Pause** | You switched tracking off for a while. Nothing is recorded, and the time shows as "No data". |
| **Pending** | Time without input that is still under the threshold. Stored as active, but it may be rewritten. |
| **Played time, open time** | For games. Played is only active time, open is all used time. |
| **Private time** | Time of an incognito window. Only the app is stored. |

## R to Z

| Word | Meaning |
| --- | --- |
| **Rewrite** | Changing stored pending time to AFK or passive at the crossing. |
| **Segment** | A stretch of time in which nothing changed. One row in the database. |
| **Settled** | The moment up to which time is stored and won't change any more. |
| **Site** | The domain of a page, like `youtube.com`. |
| **State** | Active, passive, AFK or away. |
| **Used time** | Active + passive + AFK on the main layer, without desktop time. **The** total everywhere in the app. |

## Read next

- [Words of the code](code.md)
- [Five ideas to know first](../start/five-ideas.md)
