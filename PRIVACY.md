# Privacy policy

For the Windows app **Activity Tracker** and its browser extension of the same name. Last changed: December 31, 2026.

**In short:** what is recorded stays on your PC. It is not sent to us, to other companies or to any server. There is no account, no advertising, no analytics and no crash reports.

## What the extension handles

While the app runs, the extension passes it, over the browser's Native Messaging (a direct connection between two programs on the same PC):

- the address and the title of the tab in front, and of tabs that play sound or show a video;
- whether a tab makes sound, and whether a video is playing in a page that can be seen;
- the name of the browser, the version of the extension, and whether it may run in incognito windows.

It does not read the text of pages, forms, passwords, cookies or the browser's history. It never passes on the address or title of an **incognito** tab; if you allow the extension there, the app only learns that a private window is in front.

The extension itself keeps only how its popup looks (light or dark) and what it needs until the browser is closed. It makes no network requests and loads no code from anywhere.

## What the app records

In a database on your PC, `%LOCALAPPDATA%\com.activitytracker.app\`:

- which program was in front and when, with the title of its window;
- with the extension, the site, the address and the title of the page. Most of what follows a `?` in an address is cut off, except what names the page, such as the video on YouTube or the words of a search;
- whether you were active, watching or away;
- what played in the background, such as music.

To know that, it notices **that** a key, the mouse or a gamepad was used, never which key; whether a program plays sound or uses the microphone, never the sound itself. It takes no screenshots.

The database is **not encrypted**: whoever can use your Windows account can read it. Before an update the app makes a copy of the database beside it and keeps the last five. The app's log has no titles and no addresses.

## What you decide

- Rules on the Privacy screen hide, rename or never record an app, a site, an address or a word in a title. They work before anything is stored.
- Pause and Private mode stop recording what you do; parts such as the browser, sound and microphone can be switched off in Settings → Modules.
- To delete everything, tick **Delete the application data** when uninstalling, or delete the folder above with the app closed.

## Sharing

None. The data is not sold, not used for advertising or credit decisions, not transferred to anyone and not read by us: we have no way to see it. The use of information received from the browser follows the [Chrome Web Store User Data Policy](https://developer.chrome.com/docs/webstore/program-policies/user-data-faq), including its Limited Use requirements.

The installer may download Microsoft WebView2 from Microsoft if the PC does not have it. That is a component of Windows with [Microsoft's own privacy statement](https://privacy.microsoft.com/privacystatement).

## Changes and questions

A change of this policy is made in this file, with its date. Questions: [GitHub issues](https://github.com/SashaPog/ActivityTracker/issues) (public, so don't put private data there).
