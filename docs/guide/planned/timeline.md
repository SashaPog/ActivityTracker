# Timeline

```admonish info title="Planned"
Nothing on this page is built yet. It repeats what the spec and the task list say on December 19, 2026, and may change.
```

```admonish abstract title="In short"
- A screen of its own for one day: what was when, down to the minute.
- Zoom from the whole day to 5 minutes.
- Click a bar to make a rule of it, or to hide it.
- One thing must be decided first: does dragging the mouse **zoom** or **move** the view?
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

## Example: a rule from the timeline

From 14:00 to 15:00 you watched a lecture on YouTube. The rule says *Video*. For you it was *Learning*.

1. You click the bar. At the side a panel opens.
2. *Make a rule of this* fills in the form for a [category rule](categories.md), with this address. You choose *Learning*.
3. Before you save, you see what moves: "this address: Video → Learning, 1 h".

There is no correction by hand of a single stretch: the categories come only from rules. *Hide this* in the same panel fills in the form for a [privacy rule](privacy.md). Each only if its module is on.

## What is decided

- One strip per layer, zoom, tooltip, the panel on a click.
- Nothing is corrected by hand: not the category, the times or the apps (7.0).
- For this view, the interface gets the single rows of **one** day. Otherwise it only gets sums.

## What is open

**Dragging with the mouse.** Selecting a range is no longer needed (no corrections by hand), so dragging has two possible meanings left: zoom into the dragged range, or move the visible part. Named for moving is also <kbd>Shift</kbd> + wheel. The decision has to be in the spec before it is built.

**Tasks:** 7.3.

## Read next

- [Intermediate and full Detailed](detailed.md)
- [The day strip today](../features/day-strip.md)
