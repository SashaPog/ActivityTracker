# 8. The extension talks through a helper

```admonish abstract title="In short"
- The browser starts a tiny program, and that talks to the app.
- No port is opened, and no web page can listen.
- **Status:** Built. **Since:** 0.4.0.
```

## Context

Windows knows only "Chrome is in front". Which page it shows, only the browser knows. An extension can read it, but has to get it to the app somehow.

## Options

| Option | For | Against |
| --- | --- | --- |
| **Native Messaging with a small helper** | Made for this. Only our extension may use it | One more program, and an entry in the registry |
| A small web server in the app | No helper needed | Every web page and every program could try to reach it |
| Read the address from the window | No extension at all | May break with each browser version, and would see incognito windows, too |
| The app itself as the helper | One program less | The browser starts one per profile. The large program would run several times |

```admonish info title="Options added later"
The records name the choice and its reason, but no full list of alternatives. This comparison was made when the page was written.
```

## Decision

An extension, a helper of about 260 KB, and a named pipe to the app. The helper passes messages on without reading them. It keeps nothing: if the app is not there, messages are dropped, and later the extension tells everything again.

## Consequences

**Good**

- Nothing is reachable from the network.
- The helper never has to understand a new message.

**The price**

- The extension must be installed by hand in each profile.
- After an update, the old extension runs on until it is reloaded.

**Recorded in:** `docs/spec/browser.md` §7.

## Read next

- [Titles only from confirmed tabs](confirmed-tabs.md)
- [How the extension connects](../guide/features/extension.md)
