# Privacy by design

```admonish abstract title="In short"
- What must not be seen is never stored. It isn't hidden later, it is never there.
- One place decides, the *gate*. Code that goes around it doesn't compile.
- Nothing leaves the PC, and the log holds no titles or addresses.
```

## The gate

Before the gate there are names in clear: "chrome.exe, Learn Rust, youtube.com". After it there are only names that may be stored. These are two different types in Rust, `Names` and `Cleared`.

```mermaid
flowchart LR
  N["Names<br/>from Windows and browser"] --> G{{"Gate"}}
  G --> C["Cleared"] --> D["Dictionary"] --> DB[("Database")]
  N -. "doesn't compile" .-x D
```

`crates/tracker-engine/src/collector/gate.rs`:

```rust
pub fn clear<'a>(names: Names<'a>, policy: &Policy) -> Cleared<'a> {
    if policy.private_mode {
        return Cleared::private_time(names, true);
    }
    let incognito = names.incognito;
    let cleared = apply_rules(names, policy);
    if incognito {
        of_incognito(cleared, policy.incognito)
    } else {
        cleared
    }
}
```

- It takes the names, and the *policy*: your [rules](../features/privacy-rules.md), private mode, the incognito choice.
- With private mode on, nothing else is looked at.
- `apply_rules` takes out what the winning rule hides.
- For an incognito window the title and the address are removed, whatever the rules say.
- It returns a `Cleared`. No other function can make one, and the dictionary accepts nothing else.

## Example: an incognito window

You open an incognito window at 20:00 and read for 5 minutes. The extension is allowed to run there ("Allow in Incognito" in the browser), so it can say: this window is private. It says nothing else about it.

| | Normal window | Incognito |
| --- | --- | --- |
| app | chrome.exe | chrome.exe |
| title | "Learn Rust - YouTube" | – |
| site | youtube.com | – |
| marked private | no | yes |

The dashboard shows "Private time". The title isn't in the table `titles` either.

## When in doubt, less

A browser's window title could belong to an incognito window. So it is withheld **always**, until the extension has confirmed which tab the window shows. Without the extension, browser time has no titles at all, and an incognito window is simply browser time without a site.

## What never happens

| | |
| --- | --- |
| Network | The app connects to nothing. Its windows may only load what is part of the app |
| Keyboard | The app learns *that* there was input and when, never which key |
| Log file | Numbers, lengths and app names, but no titles and addresses. A test searches the code for violations |

```admonish warning title="Watch out"
The database itself isn't encrypted. Who can use your Windows account can read the file.
```

## Read next

- [Words of tracking](../glossary/tracking.md)
- [Welcome](../../index.md): the other chapters
