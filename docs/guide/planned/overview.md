# What is planned

```admonish info title="Planned"
Nothing on this page is built yet. It repeats what the spec and the task list say on December 19, 2026, and may change.
```

```admonish abstract title="In short"
- One page per planned feature, so you can judge it **before** it is designed and built.
- Each page separates three things: what is decided, what is open, and the tasks.
- The pages only repeat what the spec and the task list say. They decide nothing.
- Next come module switches and a tidier user interface. Then privacy, then categories.
```

## The order

```mermaid
flowchart TD
  A["Steps 5–8<br/>modules, UI, widgets"] --> B["Release 0.5.2<br/>testing and fixes"]
  B --> C["Design sessions<br/>7.0 categories, 6.0 privacy, DS.1 pages"]
  C --> D["Phase 6: privacy<br/>release 0.6.0"]
  D --> E["Phase 7: categories, timeline,<br/>reports, release 0.7.0"]
  E --> F["Polish"] --> G["After the MVP"]
```

## The pages

| Page | Tasks | Open questions |
| --- | --- | --- |
| [Module switches](modules.md) | R.15 | none |
| [UI modules and the grid](dashboard-grid.md) | R.16–R.18 | the grid and plugins, later |
| [Privacy: rules and levels](privacy.md) | 6.1–6.3 | none (decided in 6.0) |
| [Privacy: PIN and quick hiding](privacy-pin.md) | 6.4–6.6 | none (decided in 6.0) |
| [Privacy: incognito, Firefox and private mode](privacy-more.md) | 6.3, 6.6 | none (decided in 6.0) |
| [Categories](categories.md) | 7.1, 7.2, 7.10 | none |
| [Categories: decisions](categories-options.md) | 7.0 | none (decided in 7.0) |
| [Timeline](timeline.md) | 7.3 | none (decided Dec 19) |
| [Intermediate and full Detailed](detailed.md) | 7.4–7.6 | none (decided in DS.1) |
| [Weekly report](weekly-report.md) | 7.7 | none (decided in DS.1) |
| [Overlay widget D and the tray widget](overlay-widgets.md) | 7.12, 7.8 | none |
| [Trust synthetic input](trust-input.md) | 7.11 | found out first, in the task |
| [Polish](polish.md) | P.1–P.4 | the list of settings |
| [After the MVP](after-mvp.md) | 8.1–8.12 | each item, later |

## How to read a page

- **Decided** stands in the spec or was decided by the owner.
- **Open** lists questions that the documents name, with the options they name.
- **Noticed while writing** lists gaps that the documents do *not* name. They have no options yet.
- Pictures of screens are sketches of the content. How it looks was decided in the page design session (DS.1, December 22): a clickable prototype in `docs/design/ds1/`.

## Read next

- [Module switches](modules.md): what comes first
- [Categories: decisions](categories-options.md): what the categories design session decided
