# The extension in the Chrome Web Store

How the owner publishes it, and the texts to paste. Nothing is published yet, and that waits until phase 8 is done (owner, Dec 31, 2026): the store reviews every update. Facts are from [Google's pages](https://developer.chrome.com/docs/webstore/publish), read on that day.

## Why there are two steps

The store gives the extension an **ID of its own**, and the app only answers extensions whose ID it knows. So the draft is uploaded first, the ID goes into the app, that app is released, and only then the extension is sent for review.

## Step 1: account and draft (owner)

1. Choose a Google account for this. The email **can't be changed later**; a separate one is a good idea. Turn on 2-step verification in it.
2. Open <https://chrome.google.com/webstore/devconsole>, accept the agreement and pay the one-time fee ($5 as far as known; the page shows it).
3. **Account** page: the publisher name (everybody sees it under "Offered by") and a contact email, then **Verify email**. If it asks whether you are a trader: a free app made as a hobby is usually **non-trader**; that is a legal statement, so read it and decide.
4. Pack the extension: `pnpm ext:store` in `app/` writes `releases/store/hourprint-extension-<version>.zip`.
5. **Items → Add new item → Choose file** → that zip → **Upload**. Don't press "Submit for review" yet.
6. Copy the **Item ID** (32 letters, also in the address bar) and give it to Claude.

## Step 2: the app learns the ID (Claude)

The store's ID becomes a second prod ID in `flavour.rs`, in the `allowed_origins` of the host manifest and in the mapping of `native-host`; the old one stays, for copies loaded from the folder. Settings → Tracking gets the link to the store as the first way to install, the folder as the second. SPEC §7.1, tests, then the release.

## Step 3: send it for review (owner)

Push first: the privacy policy has to be readable at its address. Then fill the three tabs with the texts below and press **Submit for review**. In the window that opens, untick publishing at once: after the review there are 30 days to publish by hand. Review takes days, up to a few weeks; a new developer and access to all sites make it longer.

After it is published: install it from the store in one profile, remove the copy loaded from the folder there (two at once would report twice), and check that Settings → Tracking says Connected.

## Texts: Store listing

- **Category:** Productivity → Tools. **Language:** English.
- **Store icon:** `browser-extension/icons/128.png`. **Screenshots:** `releases/store/shot-*.png` (1280 × 800, made-up data).
- **Homepage URL:** `https://github.com/SashaPog/ActivityTracker`. **Support URL:** `https://github.com/SashaPog/ActivityTracker/issues`.
- **Description:**

> Hourprint shows where your time at the PC goes. This extension is its part for the browser: it tells the Hourprint app for Windows which site is in front, so that you see time per site and page and not just "Chrome".
>
> **It needs the free Hourprint app for Windows 10 or 11.** Without the app the extension does nothing.
>
> What you get in the app:
> • time per site and page, only while you really look at it
> • videos you watch count as passive time, not as "away"
> • rules that hide, rename or never record a site; you can add one from the extension's popup
>
> Private by design: everything goes only to the app on the same PC. No account, no server, no analytics, no advertising. Incognito tabs are never reported.
>
> The app and this extension are open source: https://github.com/SashaPog/ActivityTracker

## Texts: Privacy

- **Single purpose:** Tells the Hourprint app on the same PC which browser tab is in front and what is playing, so that the app can show the user their own time per site.
- **`tabs`:** To read the address, title and sound state of the tab in front and of tabs that play, which is what the app counts time for.
- **`nativeMessaging`:** To pass this to the Hourprint app on the same PC. It is the only place data goes; the extension makes no network requests.
- **`scripting`:** To start the extension's own `video.js` in tabs that were already open when the extension was installed or updated, so that they don't have to be reloaded. Only files of the package are run.
- **Host permissions (`http://*/*`, `https://*/*`):** A video can play on any site. A content script checks whether a video is playing in the visible page and reports only yes or no, so that watching is not counted as being away. It reads no text, forms or cookies.
- **Remote code:** No.
- **Data usage:** tick **Web history** (addresses and titles of tabs). "Collected" there also means data handled only on the PC. Then tick all three statements: not sold, not used for anything else, not used for credit decisions.
- **Privacy policy URL:** `https://github.com/SashaPog/ActivityTracker/blob/master/PRIVACY.md`

## Texts: Distribution

Free, all regions. **Visibility: Unlisted** at first: only people with the link find it, the review is the same. Public later, with the website.

**Test instructions:** The extension talks to a Windows app over Native Messaging. Install the app from the link on the homepage, start it, then open any site: the popup shows "Tracking" and today's time. Without the app the popup says that the app is not running.
