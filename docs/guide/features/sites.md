# Sites: which tab is this?

```admonish abstract title="In short"
- Windows only knows "Chrome is in front". The [extension](extension.md) knows the tab.
- Both must agree: the window's title has to start with the tab's title.
- If they don't agree, the time is browser time without a site and without a title.
```

## Two witnesses

```mermaid
flowchart LR
  W["Windows<br/>chrome.exe<br/>'Pull requests - Google Chrome'"] --> M{"Does it fit?"}
  E["Extension<br/>'Pull requests'<br/>github.com/…"] --> M
  M -- yes --> Y["chrome.exe + github.com"]
  M -- no --> N["chrome.exe, no site"]
```

`crates/tracker-browser/src/tabs.rs`:

```rust
            if let Last::Tab(tab) = last
                && !tab.title.is_empty()
                && window_title.starts_with(tab.title.as_str())
                && matched.is_none_or(|m| tab.received_ms > m.received_ms)
            {
                matched = Some(tab);
            }
```

- Was the last thing this browser said a tab, and does it have a title?
- Does the window's title start with it?
- If several browsers fit (one per profile), the newest report wins.

## Example: you switch tabs

You watch a video. At 10:00:19.3 you click on a tab with GitHub.

| Time | What happens |
| --- | --- |
| 10:00:19.0 | Heartbeat: the window says "Learn Rust - YouTube" → YouTube |
| 10:00:19.3 | You switch. The extension sends the new tab at once |
| 10:00:20.0 | Heartbeat: the window says "Pull requests", the last tab too → GitHub |

The rows in the database:

| start | end | title | site |
| --- | --- | --- | --- |
| 10:00:00 | 10:00:20 | Learn Rust - YouTube | youtube.com |
| 10:00:20 | 10:01:00 | Pull requests | github.com |

Each row also has the page's [shortened address](addresses.md).

The app looks once a second, so the boundary is 10:00:20 and not 10:00:19.3.

## Example: the report comes late

This time the extension's message takes a second longer. At 10:00:20 the window shows GitHub, but the last tab known is YouTube. The titles don't fit:

| start | end | title | site |
| --- | --- | --- | --- |
| 10:00:00 | 10:00:20 | Learn Rust - YouTube | youtube.com |
| 10:00:20 | 10:00:21 | – | – |
| 10:00:21 | 10:00:40 | Pull requests | github.com |

One second without a site. The app doesn't guess.

```admonish question title="Why not simply take the window's title?"
It could belong to an incognito window whose report is still on its way. A title that shouldn't have been stored can't be taken back. A missing second hurts nobody.
```

<details>
<summary>The other cases</summary>

- **Incognito:** if the extension says so, the time is [private](../big-picture/privacy.md).
- **A page is loading:** its title changes while you look. A tab that was reported less than 2 seconds ago is trusted even if the titles differ.
- **The extension's popup is open:** it has the focus, but it belongs to the tab below it. The tab stays.
- **A dialog of the browser**, like "Save as": never a site, but not private either.
- **Several profiles:** each has its own extension, and each only speaks for its own windows.

</details>

## Read next

- [What is stored of an address](addresses.md)
- [How the extension connects](extension.md)
- [Video in the browser](video.md)
