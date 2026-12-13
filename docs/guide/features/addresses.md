# What is stored of an address

```admonish abstract title="In short"
- An address is shortened before it is stored.
- What names the page stays. What tracks you goes.
- The same video always gets the same address, however you opened it.
```

## Examples

| The browser says | Stored | Why |
| --- | --- | --- |
| `https://www.youtube.com/watch?v=abc&t=42s` | `https://youtube.com/watch?v=abc` | `v` names the video, `t` only a moment in it |
| `https://youtu.be/abc` | `https://youtube.com/watch?v=abc` | the same video |
| `https://github.com/me/app/pulls?q=open` | `https://github.com/me/app/pulls` | `q` isn't on the list for this site |
| `chrome://settings` | `chrome://settings`, site `(browser)` | a page of the browser itself |
| `file:///C:/tax.pdf` | site `(browser)`, no address | your files are nobody's business |

## The rule

What follows a `?` is dropped unless it is on a short list per site. Such parts often hold tracking codes or even passwords. This is the beginning of the list:

`crates/tracker-base/src/web/url.rs`:

```rust
pub const DEFAULT_QUERY_ALLOWLIST: &[(&str, &[&str])] = &[
    ("youtube.com", &["v", "list"]),
    ("twitch.tv", &[]),
    ("google.com", &["q"]),
    // …
];
```

Each entry is a pair: a site, and the names that may stay. For Google that is `q`, the words you searched for.

```admonish question title="Why a list of what may stay, and not of what must go?"
Nobody knows all the codes that sites put into addresses. With a list of bad ones, each new one would be stored until somebody notices.
```

```admonish warning title="Watch out"
The table `sites` holds full hosts, like `mail.google.com`. They are only grouped to `google.com` when statistics are read. So the grouping can be changed later, also for old data.
```

## Read next

- [Sites](sites.md): how the app finds out which tab it is
- [Privacy by design](../big-picture/privacy.md)
