// @ts-check
// Passes what genre.js found on to the service worker.
(() => {
  window.addEventListener("message", (event) => {
    const data = event.data;
    if (event.source !== window || data?.activityTracker !== "genre") return;
    try {
      chrome.runtime
        .sendMessage({ t: "genre", videoId: data.videoId, genre: data.genre })
        .catch(() => {});
    } catch {
      // The extension was reloaded: this copy is cut off.
    }
  });
})();
