// @ts-check
// Runs `video.js` in pages (SPEC §4.2.1): connects the pure rules of
// the page lists to `chrome.scripting`.

import { VIDEO_PING, tabsToInject } from "./videoPages.js";

/** @param {number} tabId */
function injectInto(tabId) {
  chrome.scripting
    .executeScript({ target: { tabId, allFrames: true }, files: ["video.js"] })
    .catch(() => {
      // A page no extension may touch (the web store), or a closed tab.
    });
}

/**
 * Makes sure `video.js` runs in a tab that is shown or plays (task 5.6.1):
 * tabs open for long were found without a working copy, so their videos
 * were never reported.
 * @param {{id?: number | undefined, url?: string | undefined, discarded?: boolean}} tab
 */
export async function ensureVideoScript(tab) {
  for (const tabId of tabsToInject([tab])) {
    try {
      await chrome.tabs.sendMessage(tabId, { t: VIDEO_PING });
    } catch {
      injectInto(tabId);
    }
  }
}

/**
 * Runs `video.js` in the pages already open (SPEC §4.2.1). On every start of
 * the service worker: a copy that still works there is replaced.
 */
export async function injectVideoScript() {
  for (const tabId of tabsToInject(await chrome.tabs.query({}))) {
    injectInto(tabId);
  }
}
