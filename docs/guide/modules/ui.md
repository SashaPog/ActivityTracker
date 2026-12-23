# The user interface: app/src

```admonish abstract title="In short"
- React and TypeScript, shown in windows of the app.
- It shows. It doesn't calculate statistics: Rust sends finished sums.
- All calls to Rust go through one folder, `api/`, and their types are generated.
- Two pages: the dashboard with settings, and the overlay.
```

## What is in it

| Folder or file | Holds |
| --- | --- |
| `App.tsx` | The frame: which screen, which day, which level of detail |
| `shell/` | Navigation at the left, bar at the top, status box |
| `modules/` | A manifest per UI module |
| `dashboard/` | The cards, the strip, the lists |
| `settings/` | One file per page |
| `overlay/` | The panels, a page of its own |
| `api/` | One function per command |
| `styles/tokens.css` | All colors and sizes |

## Calling Rust

`app/src/api/stats.ts`:

```ts
export function statsSummary(
  range: RangeArg,
  untilMs?: number | null,
): Promise<Summary> {
  return call("stats_summary", rangeArgs(range, untilMs));
}
```

- `"stats_summary"` is the name of the Rust function. `call` takes only names that Rust lists, with the arguments and the result that Rust gives them: a wrong name or argument does not compile.
- `RangeArg` and `Summary` aren't written by hand. `pnpm types:update` makes them from the Rust types.
- `call` turns every error into an `ApiError` with a code and a text.

If somebody renames a command, an argument or a field in Rust, TypeScript no longer compiles. Without this, the dashboard would show `undefined`.

## Example: stored plus live

The dashboard asks Rust for stored time, and once a second it receives the rest.

| | Word | from where |
| --- | --- | --- |
| stored until 10:00:00 | 42 min 10 s | the query |
| live since 10:00:00 | 7 s | the event |
| shown | **42 min 17 s** | |

Ten seconds later, the collector writes, and the border moves to 10:00:10. Now old and new parts mustn't be mixed, or 10 seconds would count twice:

`app/src/dashboard/live.ts`:

```ts
  if (live === null) return untilMs === null;
  if (untilMs === live.settled_ms) return true;
```

`untilMs` is where the stored part ends, `settled_ms` is where the live part starts. Only if both are the same may they be added. Until the new answer is there, the last picture stays.

The adding up is tested twice with the same numbers: here and in Rust for the tray. A test compares the results.

## Where logic lives

Not in components. `Dashboard.tsx` draws, and next to it lie plain files like `live.ts`, `top.ts` or `strip.ts` with functions that take values and return values. Their tests need no browser.

```admonish tip title="If you know Java"
`.tsx` files are the view, `.ts` files the presenter. A *hook* like `useCardStats` is a small object with state that tells the view when to draw again.
```

## Rules

- **Colors** only from `tokens.css`. A check finds others.
- **No network:** fonts and icons are in the package.
- **Changes** go through `change` instead of `call`. It sends them one after the other, so the last click wins.

## Modules and their manifests

`app/src/modules/` has a folder for each UI module: core, browser, background, overlay. Each has a *manifest*, a short list of what it adds:

`app/src/modules/background/manifest.ts`:

```ts
export const background: Manifest = {
  module: "background",
  cards: [
    {
      id: "background",
      area: "after",
      order: 10,
      Card: BackgroundCard,
    },
  ],
};
```

Navigation, settings and dashboard read only these lists. So none of them says "if background is on". One module never imports another; a lint rule checks that.

## Read next

- [The dashboard](../features/dashboard.md) and [The day strip](../features/day-strip.md)
- [From the database to the screen](../big-picture/to-the-screen.md)
