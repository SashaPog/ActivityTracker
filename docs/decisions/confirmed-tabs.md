# 9. Titles only from confirmed tabs

```admonish abstract title="In short"
- The title of a browser window is only stored if the extension says which tab that is.
- Better no title than one from an incognito window.
- **Status:** Built. **Since:** 0.5.1.
```

## Context

You open an incognito window. The app looks at it at the same moment in which the extension's message is still on its way. For a moment only the title is known, and it could be a private one. Before 0.5.1 it was stored.

## Options

| Option | For | Against |
| --- | --- | --- |
| **No title without confirmation** | A private title can't slip through | Without the extension, browser time has no titles at all |
| Store it and delete it later | Titles also without the extension | It was on the disk, and perhaps still is in a backup |
| Look for "Incognito" in the title | No extension needed | Depends on language and browser |

```admonish info title="Options added later"
The records name the choice and its reason, but no full list of alternatives. This comparison was made when the page was written.
```

## Decision

The title is taken out at the very beginning. Only when the tab reported by the extension fits the window is it added back.

## Consequences

**Good**

- An incognito title is never stored, not even for a second.

**The price**

- The first second after a switch is sometimes without a site.
- Who doesn't install the extension sees only "Chrome". If that should change is a question for [privacy](../guide/planned/privacy-more.md).

**Recorded in:** `docs/spec/browser.md` §7.4, `docs/AUDIT.md` O1.

## Read next

- [One gate before the database](privacy-gate.md)
- [Sites](../guide/features/sites.md)
