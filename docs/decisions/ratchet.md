# 21. The list that only gets shorter

```admonish abstract title="In short"
- There are strict limits for code. Old code that breaks them is on a list.
- The list may shrink, never grow.
- **Status:** Built. **Since:** 0.5.1.
```

## Context

Many functions and files had grown too long. Limits were needed, but with limits alone the build would have failed until all of it was repaired.

## Options

| Option | For | Against |
| --- | --- | --- |
| **Limits now, old cases on a list** | New code is good from today on. The old gets better step by step | A list that has to be kept |
| Repair everything first | Clean | Many changes at once, and risk |
| Only warnings | Nobody is stopped | Warnings are soon overlooked |
| High limits that everything passes | Green at once | Every new function may become that long |

```admonish info title="Options added later"
The records name the choice and its reason, but no full list of alternatives. This comparison was made when the page was written.
```

## Decision

`quality/baseline.json` has one entry per old violation, with its size. If it gets worse: error. If it gets better, the list has to follow, so it can't slip back. Nobody may add an entry without the owner. Only a **new** rule may bring its own old cases.

## Consequences

**Good**

- What is repaired stays repaired.

**The price**

- Sometimes one more line in an old function is refused, though it would be harmless. Then you have to tidy up first.

**Recorded in:** `docs/QUALITY.md`.

## Read next

- [Tools and checks](../guide/modules/tools.md)
- [Eight crates, enforced by the compiler](crates.md)
