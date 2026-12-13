# UI modules and the dashboard as a grid

```admonish info title="Planned"
Nothing on this page is built yet. It repeats what the spec and the task list say on December 13, 2026, and may change.
```

```admonish abstract title="In short"
- Each module brings its own parts of the user interface: menu entry, settings page, cards.
- The dashboard then only knows a list of cards. It doesn't care what they are.
- That prepares a grid on which you arrange cards yourself, and later plugins. Neither has a task yet.
- Overlay widgets get the same kind of table.
```

## How it is meant to work

Today the dashboard names each card in the code. In future, each module has a folder with a *manifest*, a short description of itself:

```mermaid
flowchart TD
  M["manifest of each module<br/>menu entry, settings, cards"] --> L["list of the modules<br/>that are on"]
  L --> N["menu"]
  L --> S["settings"]
  L --> D["dashboard"]
```

**Example.** You switch categories off. The menu entry, its settings and the card with the shares disappear at once. Nobody had to write "if categories are on" into the dashboard.

Each card asks for its own numbers. So a card that rests isn't drawn again each second.

## The grid

Each card has a name of its own. A grid would only have to remember where each one lies:

```text
┌───────────┬───────────┐
│ summary   │ browser   │
├───────────┴───────────┤
│ day strip             │
└───────────────────────┘
summary   row 1, left
browser   row 1, right
strip     row 2, both
```

This is a **seam for later**: the cards are built so that it becomes possible. Building the grid itself has no task.

## Plugins

The same holds for plugins. A part written by somebody else could add knowledge to each second, like the browser stage does today. It would run locked in (*WASM*), with a time limit and without network, and **before** the privacy gate, so the rules apply to it, too.

## Overlay widgets

Today a new widget needs changes in many places. Afterwards, one entry in a table and one component are enough. The table says: which items, which place at first, which size, which module it needs.

## What is decided

- Manifests for menu, settings pages and cards. A check stops one module from using another directly.
- One way for all settings pages to load, save and show errors. A slider saves when it is released.
- Everything works by keyboard, and contrast is checked.
- A command of a module that is off answers "module off".
- Apart from small things like these, the dashboard looks as before.

## What is open

Nothing is named for steps 6 to 8.

```admonish question title="Noticed while writing"
- Will the **grid** be built, and when? The documents only prepare it.
- Will there be **plugins**, and who may write them? The same.
```

**Tasks:** R.16.1–R.16.3 (program side), R.17.1–R.17.8 (user interface), R.18.1–R.18.2 (overlay widgets).

## Read next

- [Privacy: rules and levels](privacy.md)
- [Overlay widget D](overlay-widgets.md): the first one for the new table
- [The user interface today](../modules/ui.md)
