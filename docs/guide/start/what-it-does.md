# What the app does

```admonish abstract title="In short"
- The app runs in the tray and notes, every second, which window is in front and whether you are using it.
- It measures **attention, not open windows**: 50 open tabs count for nothing, only the one you look at counts.
- Time is split into active, passive, AFK and away.
- Everything stays on your PC, in one database file.
```

## A morning, as the app sees it

| Time | You | The app records |
| --- | --- | --- |
| 09:00 | write code in the editor | editor, **active** |
| 09:40 | watch a 12-minute video in Chrome, hands off | youtube.com, **passive** |
| 09:52 | make coffee, the editor stays open | editor, **AFK** |
| 10:00 | lock the PC and go to a meeting | nobody, **away** |

The dashboard then says: 60 minutes of *used time*, of which 40 active, 12 passive and 8 AFK. Away is shown apart, because the PC wasn't used.

## The four states

| State | Meaning |
| --- | --- |
| **active** | You used the mouse, keyboard or gamepad a short while ago |
| **passive** | No input, but something shows that you are still there: sound, a playing video, a fullscreen window or a call |
| **AFK** | "Away from keyboard": no input for a while, and no such sign |
| **away** | The PC is locked, asleep or off |

"A while" depends on the app: 3 minutes normally, 5 in a browser (people read), 1 in a game.

```admonish question title="Why"
Most trackers say "game: 4 hours". That is true and useless if you were in the kitchen for one of them. Splitting the time gives the honest answer: open 4 h, played 3 h.
```

## What you see

- **Dashboard:** totals for a day, week or month, the top sites, apps and games, and a colored strip of the day.
- **Tray icon:** today's time, pause, and a way to the dashboard.
- **Overlay:** a small panel that can float over other windows.
- **Browser extension:** tells the app which tab is open. Without it a browser is just one app.

## What it doesn't do

- It never connects to the internet. No account, no telemetry, no update check.
- It doesn't record what you type, only *that* there was input.
- It runs on Windows 10 and 11 only.

## Read next

- [Five ideas to know first](five-ideas.md)
- [Privacy by design](../big-picture/privacy.md), if that is your first question
