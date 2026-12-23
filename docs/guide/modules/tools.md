# Tools and checks

```admonish abstract title="In short"
- `devtools/` holds small Rust programs for developers. They are never shipped.
- `app/scripts/` holds the checks and helpers behind the `pnpm` commands.
- `pnpm check:all` runs all checks, in under a minute once everything is compiled.
- Old sins are on a list. It may get shorter, never longer.
```

## The Rust helpers

| Command | What it does |
| --- | --- |
| `pnpm db:copy-prod` | Copies your real database to the dev app. The real one is only read |
| `pnpm db:measure` | How long does each query take, today and after years of use? |
| `pnpm perf` | Memory and processor time of a release build |
| `pnpm url-keys` | Which parts of addresses are worth keeping? |

`devtools/code-shape` reads the Rust code and reports functions with too many parameters or too deep nesting.

## The checks

`pnpm check:all` runs these at the same time:

| Check | Finds |
| --- | --- |
| `cargo fmt`, Prettier | Ugly layout |
| `cargo test`, Vitest | Broken logic |
| Clippy, ESLint, Stylelint | Common mistakes, functions that are too long |
| Type checks | Fields that don't exist |
| Knip | TypeScript that nobody uses |
| Sizes and copies | Files that are too long, the same code twice |
| Release check | Versions that differ, files that mustn't ship |

`pnpm check:fast` only looks at what you changed and takes about 5 seconds.

## Example: the list of old sins

The limit for a function is 60 lines. When the limits came, some functions were longer. They were listed with their size in `quality/baseline.json`. Today one entry is left, an exception that is allowed on purpose. A listed violation is treated like this:

| What you do | What the check says |
| --- | --- |
| A new function with 61 lines | Error |
| A listed one grows from 64 to 65 | Error: "an old violation may not grow" |
| It shrinks from 64 to 62 | "Better than the list says. Run `pnpm quality:update`" |
| It shrinks to 58 | The same, and the entry disappears |

So the code can only get better, and nobody had to repair everything at once.

```admonish question title="Why not just raise the limit?"
Then every new function may be that long, too. The list is an exception for **old** code, with a name on each entry.
```

```admonish warning title="Watch out"
Never add to the list and never switch off a check to get through. If a function is too long, it usually does two things. Split it there.
```

## Other helpers

- `pnpm types:update`: makes the TypeScript types from Rust.
- `pnpm ext:dev`: makes the dev copy of the extension.
- `pnpm docs:build`: builds this guide and checks its links and quoted code.
- `pnpm release:check`: looks into the finished installer.
- `pnpm licenses:update`: collects the licenses of everything shipped.

## Read next

- [Run it on your PC](../start/run-it.md)
- [Cut a release](../how-to/release.md)
- [Find out why a time is wrong](../how-to/wrong-time.md)
