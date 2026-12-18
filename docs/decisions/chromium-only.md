# 12. Only Chromium browsers for now

```admonish abstract title="In short"
- Chrome, Edge, Brave and their relatives work. Firefox doesn't.
- The messages are neutral, so it can be added.
- **Status:** Built. Firefox is task 8.11. **Since:** 0.4.0.
```

## Context

Before the extension was begun, the owner was asked whether Firefox is needed. It works in a similar way, but how the extension and the helper are registered differs.

## Options

| Option | For | Against |
| --- | --- | --- |
| **Only Chromium** | One extension for six browsers | In Firefox there are no sites, only "Firefox" |
| Both from the beginning | Nobody is left out | Twice the testing |

```admonish info title="Options added later"
The records name the choice and its reason, but no full list of alternatives. This comparison was made when the page was written.
```

## Decision

Only Chromium for now (owner, Dec 11). Messages and helper contain nothing that only Chrome knows, so adding Firefox needs no rework.

## Consequences

**Good**

- One extension, plain JavaScript, no build step.

**The price**

- Firefox time is app time without sites, and its private windows aren't recognized. Session 6.0 decided that no Firefox titles are stored until it is supported ([privacy](../guide/planned/privacy-more.md)).

**Recorded in:** `docs/TASKS.md` 4.0 and 8.11, `docs/SPEC.md` §0.

## Read next

- [The overlay is made of small, ordinary windows](overlay.md)
- [After the MVP](../guide/planned/after-mvp.md)
