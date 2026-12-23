# Weekly report

```admonish info title="Planned"
Nothing on this page is built yet. It repeats what the spec and the task list say on December 19, 2026, and may change.
```

```admonish abstract title="In short"
- A look back at last week, Monday to Sunday. Older weeks are one click back.
- Two versions: a short one to glance at, a long one to study.
- It compares with the week before.
- It is made on your PC and stays there. A small message says that it is ready.
```

## How it is meant to work

Monday morning, you open the app for the first time. Windows shows "Weekly report ready". It is a message from your own PC, nothing comes from the network.

The **short** version holds:

```text
Week of 7–13 December

Used            31 h 20 min
                Active 24 h · Passive 5 h · AFK 2 h 20 min

Work            14 h    +2 h    (+17 %)
Entertainment    9 h    −3 h    (−25 %)
Games            5 h    ±0

Focus work      12 h    +1 h
Distracting      6 h    −2 h

Longest focus   1 h 35 min
Most used day   Wednesday
```

The numbers are made up. This is how a change is calculated: last week 14 h, the week before 12 h. That makes +2 h, and 2 of 12 is 17 %.

The **detailed** version adds:

- the top 10 of each block, and the game sessions,
- the [heatmap](detailed.md),
- context switches per day,
- the change of **all** categories, and the [productivity](categories.md#two-labels) per day.

## Without categories

The report works, but leaves out what it can't know: shares and changes of categories, and the productivity. A focus session then goes by app.

## What is decided

- Content and both versions, as above.
- It opens on last week; ◀ ▶ go to older weeks.
- The week starts on Monday at the hour your day starts (04:00 unless changed), as on the dashboard. That hour gets a field in *Settings → General*.
- The message "Weekly report ready" can be switched off there, too. The report stays in the app.
- It is a [module](../features/modules.md) with its own page. It only reads and stores nothing.
- Hidden time stays hidden: the report uses the same numbers as everything else. Aliases appear with their alias.

## What is open

How the page looks was settled in the design session (DS.1) on December 22. What it says about categories follows the [decisions of session 7.0](categories-options.md).

**Tasks:** 7.7.

## Read next

- [Overlay widget D and the tray widget](overlay-widgets.md)
- [Categories: decisions](categories-options.md)
