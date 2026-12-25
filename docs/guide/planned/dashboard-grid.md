# The dashboard as a grid, and plugins

```admonish info title="Planned"
Nothing on this page is built yet, and neither idea has a task. It may change.
```

```admonish abstract title="In short"
- A **grid**: you arrange the cards of the dashboard yourself.
- **Plugins**: parts written by others add knowledge to each second.
- What they would build on exists: each [module](../features/modules.md) lists its own cards, and the collector takes [stages](../modules/engine.md).
```

## The grid

Each card has a name of its own and asks for its own numbers. A grid would only have to remember where each one lies:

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

## Plugins

A part written by somebody else could add knowledge to each second, like the browser stage does today. It would run locked in (*WASM*), with a time limit and without network, and **before** the privacy gate, so the rules apply to it, too.

## What is open

- Will the grid be built, and when?
- Will there be plugins, and who may write them?

## Read next

- [Privacy rules](../features/privacy-rules.md)
- [The user interface today](../modules/ui.md)
