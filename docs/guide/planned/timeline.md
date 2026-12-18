# Timeline and manual fixes

```admonish info title="Planned"
Nothing on this page is built yet. It repeats what the spec and the task list say on December 13, 2026, and may change.
```

```admonish abstract title="In short"
- A screen of its own for one day: what was when, down to the minute.
- Zoom from the whole day to 5 minutes.
- Select a stretch and correct it: another category, a rule, or hide it.
- One thing must be decided first: does dragging the mouse **zoom** or **select**?
```

## How it is meant to work

```text
     9:00   10:00  11:00
main ██████░░███▒▒▒ away ██
back       ▬▬▬▬▬▬
```

| | Meaning |
| --- | --- |
| Full color | Active, in the color of the category |
| Lighter | Passive |
| Grey, hatched | AFK |
| Empty with a word | Away |
| Thin strip below | What played in the background |

If categories are off, the colors show the state, as in today's [day strip](../features/day-strip.md).

Point at a bar, and it says: app, title, address, state, duration.

## Zoom

- The mouse wheel zooms around the pointer, from a day to 5 minutes.
- Buttons: whole day, active hours, 6 h, 1 h.
- Today's strip joins tiny pieces so that it looks calm. The further you zoom in, the less is joined. At the end you see each stored row.

## Example: correct the category

From 14:00 to 15:00 you watched a lecture on YouTube. The rule says *Video*. For you it was *Learning*.

1. You select 14:00 to 15:00. The selection snaps to the edges of the rows in it: a correction always covers whole rows.
2. At the side a panel opens. You choose *Learning*. The productivity becomes Learning's default.

| start | end | site | category | by hand |
| --- | --- | --- | --- | --- |
| 14:00 | 14:25 | youtube.com | ~~Video~~ **Learning** | 1 |
| 14:25 | 15:00 | youtube.com | ~~Video~~ **Learning** | 1 |

"By hand" protects the rows: if you change rules later, they stay.

The panel offers two more things: *Make a rule of this* fills in the form for a [category rule](categories.md), and *Hide this* the one for a [privacy rule](privacy.md). Both only if that module is on.

## What is decided

- One strip per layer, zoom, tooltip, selecting, the panel.
- Only the category can be corrected. Times and apps can't: the documents don't plan that.
- For this view, the interface gets the single rows of **one** day. Otherwise it only gets sums.

## What is open

**Dragging with the mouse has two meanings.** Named so far:

| Option | Zoom | Select |
| --- | --- | --- |
| A | Drag | <kbd>Shift</kbd> + drag |
| B | Drag | Drag, after switching on a "select" mode |

Moving the visible part also needs a gesture. Named are dragging and <kbd>Shift</kbd> + wheel; dragging would then have a third meaning. The decision has to be in the spec before it is built.

```admonish question title="Noticed while writing"
If you select 14:10 to 14:20 in the middle of a row from 14:00 to 14:25: is the **whole** row corrected, or is it cut into three? The spec speaks of "selected segments", that is whole rows, and of "drag-selecting a range".
```

**Tasks:** 7.3.

## Read next

- [Intermediate and full Detailed](detailed.md)
- [The day strip today](../features/day-strip.md)
