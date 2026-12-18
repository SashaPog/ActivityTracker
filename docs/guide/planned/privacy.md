# Privacy: rules and levels

```admonish info title="Planned"
Nothing on this page is built yet. It repeats what the spec and the task list say on December 18, 2026, after the privacy design session (6.0), and may change.
```

```admonish abstract title="In short"
- You write rules: "Reddit is called *Reading*", "this app isn't recorded", "my bank is shown only with the PIN".
- A rule works **before** anything is stored. What *Alias* and *Ignore* hide is never in the database.
- Four levels: Normal, Hidden, Alias, Ignore.
- The time itself always stays honest.
```

## The levels

| Level | What you see | What is stored |
| --- | --- | --- |
| **Normal** | Name, title, address | Everything, as today |
| **Hidden** | Without the PIN: the rule's alias, or "Private time". With it, in the dashboard: everything | Everything |
| **Alias** | A name you chose: "Reading" | Only the alias, the state and the times. The address only as a *hash*, a fingerprint that can't be turned back |
| **Ignore** | Nothing, or "Private time" | Nothing, or only the duration. You choose per rule |

The difference: with *Alias* and *Ignore* the secret doesn't exist on the disk. With *Hidden* it does, and the PIN stands before it. That is why Hidden can also be lifted again, and why a new Hidden rule also hides what was recorded before.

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

## Example: the bank is Hidden

Rule: domain `bank.example` → Hidden, with the alias "Finance". You are there for 20 minutes.

| | Without the PIN | With the PIN |
| --- | --- | --- |
| Dashboard | Chrome → Finance, 20 min | Chrome → bank.example → My account, 20 min |
| Overlay, tray | Finance | Finance |

Without an alias, "Private time" stands where "Finance" stands here.

## What a rule can match

| Type | Example | Hits |
| --- | --- | --- |
| `url` | one address | Exactly this page |
| `domain` | `reddit.com` or `*.reddit.com` | One host, or also all below it |
| `title` | `diary` | Each window or tab with this word |
| `app` | `signal.exe` | The whole app |

If several fit, the most specific one wins: page, then domain, then title, then app. At the same rank, the more private one wins: *Ignore*, then *Alias*, then *Hidden*. The order is fixed. Instead of a setting, the rule form has a test box: type an address or a window title, and it shows which rule wins and which others fit too.

## Example: two rules

`*.reddit.com` → alias "Reading", and the page `reddit.com/r/diary` → ignore. On that page nothing is recorded, on all others it says "Reading".

## What was recorded before

A new *Alias* or *Ignore* rule offers "Also apply to past data". Yesterday's two hours on Reddit then become "Reading": the names are cleared, the time stays. Nothing is deleted, so the totals of past days stay the same. A *Hidden* rule needs no such step: the data is there, and it is simply shown differently.

```admonish question title="Why a hash at all?"
So that the app can answer "was this address ever under an alias?": you type it in, and the fingerprints are compared. A secret part of the calculation, the *salt*, lies in its own file next to the database.
```

<details>
<summary>How the rules themselves are kept</summary>

The rules are stored as plain text (decided in 6.0). In the app, the PIN guards them. But somebody with a copy of the database file can read which address stands behind "Reading", and the Hidden data too.

So this protects against somebody who looks at the dashboard on your PC. It does **not** protect against a copy of the file, malware or an admin on your account. Encrypting the rules is an idea for later.

</details>

## What is decided

- Rules work before storing, for everything: also music in the background, and the log.
- Aliases and rules apply everywhere in the app.
- Privacy is always on: there is no switch for it. A rule stops only when it is deleted, with the PIN.
- Rules work from the next second on. Old data changes only if you ask for it ("Also apply to past data"), or by itself for Hidden.

**Tasks:** 6.1 (salt and tables), 6.2 (rules), 6.3 (rules in use), 6.7 (release 0.6.0).

## Read next

- [Privacy: PIN and quick hiding](privacy-pin.md)
- [Privacy: incognito, Firefox and private mode](privacy-more.md)
- [The privacy gate](../../decisions/privacy-gate.md), which is already there
