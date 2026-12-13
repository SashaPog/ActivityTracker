# Five ideas to know first

```admonish abstract title="In short"
- **Heartbeat:** one observation per second.
- **Segment:** a stretch of time in which nothing changed. This is what is stored.
- **State:** active, passive, AFK or away.
- **Pending:** time without input that may still turn out to be AFK.
- **Layer:** the main track, and two side tracks for what plays in the background.
```

## 1. Heartbeat

Once a second the app looks at the PC and writes down what it sees: which window is in front, when you last touched the mouse, whether there is sound. That note is a *heartbeat*.

A day has 86,400 seconds. Storing one row for each would be a lot of rows that all say the same. So:

## 2. Segment

Heartbeats that say the same are merged into one *segment*: a start, an end, and what was going on.

```text
14:00:00  editor, active  ┐
14:00:01  editor, active  ├─►  14:00:00 – 14:00:03  editor, active
14:00:02  editor, active  ┘
14:00:03  chrome, active  ───►  14:00:03 – …         chrome, active
```

Each heartbeat stands for one full second, so the one of 14:00:02 reaches to 14:00:03. As soon as anything changes (app, title, tab or state), a new segment starts.

## 3. State

Each segment has one of the four [states](what-it-does.md#the-four-states).

## 4. Pending

At 14:00:30 you stop typing. Are you thinking, or gone? Nobody can know yet. The app records the time as active, but remembers it as *pending*.

- You type again at 14:01:10: you were there. It stays active.
- Nothing until 14:03:30: you have been gone for 3 minutes. The app goes **back** and changes the time since 14:00:30 to AFK.

```admonish question title="Why"
Without going back, each break would begin with 3 minutes of "active" that never happened. Ten breaks a day would add half an hour of false work.
```

[Example: you leave the desk](../big-picture/leaving-the-desk.md) shows this with real database rows.

## 5. Layer

You write in the editor while music plays. Both are true, but you only have one attention. So there are three tracks:

| Layer | Holds | In the totals |
| --- | --- | --- |
| `main` | What is in front. Never two things at once | yes |
| `bg_watch` | A video you can see beside it | no, shown apart |
| `bg_audio` | Music or another sound | no, shown apart |

## Read next

- [The parts](../big-picture/parts.md): who does what
- [Words of tracking](../glossary/tracking.md): all terms in one place
