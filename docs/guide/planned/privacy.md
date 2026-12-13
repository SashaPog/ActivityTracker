# Privacy: rules and levels

```admonish info title="Planned"
Nothing on this page is built yet. It repeats what the spec and the task list say on December 13, 2026, and may change.
```

```admonish abstract title="In short"
- You write rules: "Reddit is called *Reading*", "this app isn't recorded".
- A rule works **before** anything is stored. What it hides is never in the database.
- Three levels are in the spec: Normal, Alias, Ignore. A fourth, **Hidden**, is an idea to decide about.
- The time itself always stays honest.
```

## The levels

| Level | What you see | What is stored |
| --- | --- | --- |
| **Normal** | Name, title, address | Everything, as today |
| **Alias** | A name you chose: "Reading" | Only the alias, the state and the times. The address only as a *hash*, a fingerprint that can't be turned back |
| **Ignore** | Nothing, or "Private time" | Nothing, or only the duration. You choose per rule |
| **Hidden** (idea) | Nothing without the PIN. With it, everything | Everything, with a mark |

The difference: with *Alias* and *Ignore* the secret doesn't exist on the disk. With *Hidden* it does, and the PIN stands before it.

## Example: Reddit is called "Reading"

Rule: domain `*.reddit.com` → alias "Reading". You read there from 20:00 to 20:30.

| | without a rule | with the rule |
| --- | --- | --- |
| `app_id` | chrome.exe | chrome.exe |
| `title_id` | "r/rust - …" | – |
| `site_id`, `url_id` | reddit.com, the page | – |
| `alias_id` | – | "Reading" |
| `addr_hash` | – | `9f2c41…` |
| `state` | active | active |
| 20:00–20:30 | yes | yes |

The dashboard, the tray, the overlay and later the report all show "Reading, 30 min". They can't show anything else: it isn't there.

## What a rule can match

| Type | Example | Hits |
| --- | --- | --- |
| `url` | one address | Exactly this page |
| `domain` | `reddit.com` or `*.reddit.com` | One host, or also all below it |
| `title` | `diary` | Each window or tab with this word |
| `app` | `signal.exe` | The whole app |

If several fit, the most specific one wins: page, then domain, then title, then app. At the same rank, *Ignore* beats *Alias*.

## Example: two rules

`*.reddit.com` → alias "Reading", and the page `reddit.com/r/diary` → ignore. On that page nothing is recorded, on all others it says "Reading".

```admonish question title="Why a hash at all?"
So that the app can answer "was this address ever under an alias?": you type it in, and the fingerprints are compared. Somebody with a copy of the database can't do that, because a secret part of the calculation, the *salt*, lies elsewhere and is encrypted.
```

<details>
<summary>How the rules themselves are kept</summary>

A list of rules is itself a secret. So the patterns are encrypted with a key that belongs to your Windows account. A copied database shows "alias Reading", but not what is behind it.

If a rule can't be decrypted, nobody knows what it hides. Then time becomes "Private time" to be on the safe side. Which time exactly is for session 6.0.

This protects against somebody who looks at the dashboard or has a copy of the file. It does **not** protect against malware or an admin on your account.

</details>

## What is decided

- Rules work before storing, for everything: also music in the background, and the log.
- Aliases and rules apply everywhere in the app.
- Switching the privacy **module** off removes only the page and the buttons. Existing rules go on working. A rule stops only when it is deleted, with the PIN (owner).
- Rules work from the next second on. Old data stays, unless you ask to remove it.

## What is open

1. **Is there a level Hidden?** Stored, but shown only with the PIN. It needs a step in the database, because neither the rules nor the segments know it today.
2. **If yes: who sees hidden names after the PIN?** Only the dashboard, or also overlay and tray?
3. **An unreadable rule:** which time becomes "Private time"?

**Tasks:** 6.0 (design session), 6.1 (encryption), 6.2 (rules), 6.3 (rules in use), R.15.7 (module), 6.7 (release 0.6.0).

## Read next

- [Privacy: PIN and quick hiding](privacy-pin.md)
- [Privacy: incognito and other questions](privacy-more.md)
- [The privacy gate](../../decisions/privacy-gate.md), which is already there
