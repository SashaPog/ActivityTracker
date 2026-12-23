# Video in the browser

```admonish abstract title="In short"
- A small script in each web page answers one question: does a video play here that can be seen?
- Muted videos count only if they are large. Ads and GIFs stay out.
- A paused video is not a video, even in fullscreen.
- It works for a video on your second monitor, too.
```

## Why sound isn't enough

A film with subtitles and no sound is still a film. And sound alone can't tell a film from a song. So the extension looks at the videos themselves.

## Step by step

1. The script `video.js` runs in each page. It listens for "video starts", "pauses", "ends".
2. When something happens, it looks which videos play, and whether the page can be seen at all.
3. It sends yes or no to the extension. **Nothing** about the page or the video.
4. The extension combines all pages and tells the app when the answer changes.
5. In the app this is the [passive signal](passive.md) *video*.

## What counts

`browser-extension/video.js`:

```js
    const videos = playingVideos();
    // …
    report(videos.some((v) => !isSilent(v) || isLarge(v)));
```

In words: is there **some** playing video that isn't silent, or else is large?

| Video | Counts | Why |
| --- | --- | --- |
| YouTube with sound | yes | not silent |
| A film, muted, fills the page | yes | large |
| A small muted ad | no | silent and small |
| A film, paused | no | doesn't play |
| A film in a tab behind another | no | the page can't be seen |

*Large* is at least 30 % of the page's area, or 400,000 pixels, about 854 × 480.

## Example: paused in fullscreen

You watch a film in fullscreen and pause it at 21:00 to answer the door. The window still covers the whole screen. For a normal app that would be a passive signal.

In a browser it isn't. The extension knows better: nothing plays. After 5 minutes the time since your last input turns into AFK.

`crates/tracker-browser/src/stage.rs`:

```rust
            let window = PassiveReason::AUDIO | PassiveReason::FULLSCREEN;
            draft.signals = draft.signals.without(window);
            if tab.audible && sound {
                draft.signals |= PassiveReason::AUDIO;
            }
```

- What *Windows* said about sound and fullscreen is removed.
- Sound counts again only if the **tab in front** plays it, and not just any tab.

This only happens if the extension has confirmed the tab. Without it, the signals from Windows are all there is.

## Example: the film on the second monitor

You code on the left, and a film runs on the right. You stop typing at 13:01:59. The editor is in front, with a limit of 3 minutes.

| start | end | state | app | reason |
| --- | --- | --- | --- | --- |
| 13:00:01 | 13:01:59 | active | code.exe | 0 |
| 13:01:59 | 13:10:00 | **passive** | code.exe | 8 |

You are watching, so you are there. The time still belongs to the editor, because that is in front. That the film ran is stored on a [layer of its own](background.md).

```admonish question title="Why doesn't the film get the time?"
Used time belongs to one thing, the one in front. Otherwise one hour would become two.
```

<details>
<summary>Details: holding and forgetting</summary>

- A video counts for 5 more seconds after it stopped, so a playlist is one piece.
- While one plays, the script reports every 5 seconds. If a page is silent for 15 seconds, it has crashed and is forgotten.
- Pages that were open before the extension started get the script afterwards.

</details>

## Switched off

*Video* is a [module](modules.md) that needs *Browser*. When it is off, the app tells the extension, and the extension stops watching the pages.

## Read next

- [Background](background.md)
- [Passive](passive.md)
