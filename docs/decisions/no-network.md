# 11. No network, at all

```admonish abstract title="In short"
- The app sends nothing and loads nothing.
- Also no reports of errors, no search for updates.
- **Status:** Built. **Since:** the first version.
```

## Context

The app knows a great deal about a person. The simplest promise is the one that can be checked: it never talks to the internet.

## Options

| Option | For | Against |
| --- | --- | --- |
| **Nothing at all** | Easy to promise and to check | Comfort is missing: no updates, no sync |
| Only with permission | More features possible | Each question is a chance to click wrongly. The promise gets a "but" |
| Anonymous statistics | The developer would see what is used | With such data, hardly anything is really anonymous |

```admonish info title="Options added later"
The records name the choice and its reason, but no full list of alternatives. This comparison was made when the page was written.
```

## Decision

No network calls, no telemetry, no fonts or scripts from elsewhere. Fonts and icons are in the package. The windows have a rule that forbids them to load anything from outside.

## Consequences

**Good**

- The promise can be checked with a firewall.
- Works on a PC without internet.

**The price**

- A new version has to be fetched by hand.
- Pictures of sites are letters on a color, not real icons. An idea for that is on the [list for later](../guide/planned/after-mvp.md).
- Backups lie on the same disk. If it dies, the data is gone.

**Recorded in:** `docs/SPEC.md` §0 and §9.9.

## Read next

- [Only Chromium browsers for now](chromium-only.md)
- [Privacy by design](../guide/big-picture/privacy.md)
