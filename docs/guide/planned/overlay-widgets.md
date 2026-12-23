# Overlay widget D and the tray widget

```admonish info title="Planned"
Nothing on this page is built yet. It repeats what the spec and the task list say on December 23, 2026, and may change.
```

```admonish abstract title="In short"
- **Widget D** shows today's categories in the overlay, as a fourth panel next to Pill, Card and Blocks.
- The **tray widget** is a small window at the tray: today at a glance, without opening the dashboard.
- They have little in common. One floats over games, the other appears on a click.
```

## Widget D: categories

```text
┌──────────────────────┐
│ Work        ████ 3 h │
│ Games       ██  1 h  │
│ Communic.   █  40 min│
└──────────────────────┘
```

- The top categories of the day with bars.
- Each part can be switched on and off, as with the other widgets.
- It stands alone or together with the others, in one panel or its own.
- Alias time counts in the category of its alias, without its name.
- Without the module [categories](categories.md) it isn't offered.

It is the first widget to be added to the [widget table](../modules/overlay.md): one entry and one component.

## The tray widget

You right-click the tray icon and choose *Show widget*. A window of 320 × 220 appears near it:

```text
┌────────────────────────┐
│ Today      5 h 12 min  │
│ Browser    2 h 05 min  │
│ Games      1 h 10 min  │
│ Apps       1 h 57 min  │
└────────────────────────┘
```

Click anywhere else, and it is gone. It is really gone: like the dashboard, the window is destroyed and needs no more memory.

| | Overlay | Tray widget |
| --- | --- | --- |
| For | While playing | A quick look |
| Shown | As long as it is on | Until you click elsewhere |
| Can be clicked | No | It is an ordinary small window |
| Content | What you choose | The *Compact* view of today |

## What is decided

- All of the above. Widget C (Blocks) stays as it is.
- The tray widget gets its own short list of allowed commands, as each window has.

## What is open

The documents name no question. The design session (DS.1) settled the looks on December 22.

**Tasks:** 7.12 (widget D, after 7.1), 7.8 (tray widget).

## Read next

- [Trust synthetic input](trust-input.md)
- [The overlay today](../features/overlay.md) and [the tray today](../features/tray.md)
