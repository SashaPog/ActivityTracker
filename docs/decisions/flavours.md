# 14. Two flavours: prod and dev

```admonish abstract title="In short"
- The app you use daily and the one you develop are separate in everything.
- A mistake while developing can't damage real data.
- **Status:** Built. **Since:** 0.3.0.
```

## Context

The owner uses the app every day and develops it on the same PC. An unfinished change that writes nonsense must not reach the real database.

## Options

| Option | For | Against |
| --- | --- | --- |
| **Two identities** | Both run at once. Nothing can be mixed up | Everything exists twice: folder, icon, extension |
| One app, with a switch | Less to set up | One wrong click, and the test writes into real data |
| Develop on another PC | Fully separate | Needs another PC, and real data to test with |

```admonish info title="Options added later"
The records name the choice and its reason, but no full list of alternatives. This comparison was made when the page was written.
```

## Decision

Two identifiers, and from them follow two data folders, two pipes, two extensions and two icons (dev is orange). A debug build that has the prod identifier refuses to start. Dev never starts with Windows.

## Consequences

**Good**

- Dev and prod can run side by side and be compared.
- `pnpm db:copy-prod` brings real data to dev. The other way doesn't exist.

**The price**

- Two extensions in the browser.
- If both run, both need memory.

**Recorded in:** `docs/SPEC.md` §0, `docs/spec/browser.md` §7.1.

## Read next

- [Only steps forward, with a backup](migrations.md)
- [Run it on your PC](../guide/start/run-it.md)
