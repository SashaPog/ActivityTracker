# Privacy rules

```admonish abstract title="In short"
- You write rules: "Reddit is called *Reading*", "this app isn't recorded", "my bank is shown only with the PIN".
- A rule works **before** anything is stored. What *Ignore* hides is never in the database, and neither is what *Alias* hides, unless you told it to keep the real name.
- You write them on the *Privacy* screen, or in two clicks in the browser and the tray.
- With *Alias* the time stays honest. With *Ignore* you choose whether it is kept.
```

## The levels

| Level | What you see | What is stored |
| --- | --- | --- |
| **No rule** | Name, title, address | Everything |
| **Hidden** | Without the PIN: the rule's cover name, or "Private time". With it, in the dashboard: everything | Everything |
| **Alias** | A name you chose: "Reading" | Only the alias, the state and the times. The address only as a *hash*, a fingerprint that can't be turned back |
| **Ignore** | Nothing, or "Private time" | Nothing, or only the duration. You choose per rule |

A new *Alias* rule asks whether to **keep the real name in the database**. If it does, the name lies apart, no screen shows it (not even after the PIN), and deleting the rule brings it back.

The difference: with *Ignore*, and with *Alias* without that choice, the secret doesn't exist on the disk. With *Hidden* it does, and the [PIN](privacy-pin.md) stands before it. That is why a Hidden rule can be lifted again, and why a new one also hides what was recorded before.

## Example: Reddit is called "Reading"

Rule: site `*.reddit.com` → alias "Reading". You read there from 20:00 to 20:30.

| | without a rule | with the rule |
| --- | --- | --- |
| `app_id` | chrome.exe | chrome.exe |
| `title_id` | "r/rust - …" | – |
| `site_id`, `url_id` | reddit.com, the page | – |
| `alias_id` | – | "Reading" |
| `addr_hash` | – | `9f2c41…` |
| `state` | active | active |
| 20:00–20:30 | yes | yes |

The dashboard, the tray and the overlay all show "Reading, 30 min". They can't show anything else: it isn't there.

## What a rule can match

| Type | Example | Hits |
| --- | --- | --- |
| Address | `reddit.com/r/diary` | This page |
| Site | `reddit.com` or `*.reddit.com` | One host, or also all below it |
| Title | `diary` | Each window or tab with this word |
| App | `signal.exe` | The whole app |

If several fit, the most specific one wins: address, then site, then title, then app. At the same rank, the more private one wins: *Ignore*, then *Alias*, then *Hidden*. The order is fixed.

## Writing a rule

| Where | What it makes |
| --- | --- |
| *Privacy* screen, *Add rule* | Any rule. A search in your history fills in the pattern |
| The extension's popup, *Hide or change this site…* | Opens the app's rule window: a new rule for the whole site, or the rule the site is under, to change or delete it |
| The tray, *Hide current app…* | *Ignore* for the app you were in last |

Adding a rule never needs the PIN: it only hides more.

## What was recorded before

A new *Alias* or *Ignore* rule can also clean up the past. You choose, and it says that it **cannot be undone**: a check box in the rule window, *Yes / No / Cancel* in the tray's box.

| Rule | What happens to yesterday's two hours |
| --- | --- |
| Alias | They become "Reading". The names are removed, the time stays |
| Ignore, keep the time | They become "Private time" |
| Ignore, no time | They are removed |
| Hidden | Nothing to do: the data stays and is covered |

**Back again.** When you delete an *Alias* rule that kept the real names, they come back, titles and pages too. A rule without them cannot bring them back, and the app says so. A rule made before this choice existed can give its past time back to the site or address: the fingerprint tells which time was its.

```admonish warning title="Watch out"
A backup made before the rule still holds the names. See [Backups and upgrades](backups.md).
```

## How the rules themselves are kept

The rules are stored as plain text. In the app, the PIN guards them. But somebody with a copy of the database file can read which address stands behind "Reading", and the Hidden data too.

So this protects against somebody who looks at the dashboard on your PC. It does **not** protect against a copy of the file, malware or an administrator on your account.

```admonish question title="Why a hash at all?"
So that the app can later answer "was this address ever under an alias?": you type it in, and the fingerprints are compared. A secret part of the calculation, the *salt*, lies in its own file next to the database.
```

## Read next

- [The PIN](privacy-pin.md)
- [Incognito, Firefox and private mode](private.md)
- [Privacy by design](../big-picture/privacy.md): how the gate applies the rules
