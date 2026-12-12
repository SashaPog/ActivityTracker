// @ts-check
// Content script (SPEC §4.2.1): tells the service worker whether a video is
// playing on this page while the page can be seen. Nothing about the page or
// the video is read or sent, only yes or no. A classic script: content
// scripts cannot be ES modules.
(() => {
  /** While a video plays it is checked, and reported again, this often. */
  const CHECK_MS = 5_000;
  /** Media events that can start or stop a video; they do not bubble. */
  const EVENTS = ["playing", "pause", "ended", "emptied", "loadeddata"];

  let reported = false;
  /** @type {ReturnType<typeof setInterval> | undefined} */
  let timer;

  function isPlaying() {
    // Hidden: a background tab, a minimized or a fully covered window.
    if (document.visibilityState !== "visible") return false;
    return [...document.querySelectorAll("video")].some(
      (v) => !v.paused && !v.ended && v.readyState >= v.HAVE_CURRENT_DATA,
    );
  }

  /** @param {boolean} playing */
  function report(playing) {
    // A report while playing is repeated: the service worker forgets pages
    // that went silent (a crash) and may have been restarted.
    if (!playing && !reported) return;
    reported = playing;
    clearInterval(timer);
    timer = playing ? setInterval(update, CHECK_MS) : undefined;
    try {
      chrome.runtime.sendMessage({ t: "video", playing }).catch(() => {
        // The service worker is restarting: the next report gets there.
      });
    } catch {
      // The extension was reloaded; this copy of the script is orphaned.
      stop();
    }
  }

  function update() {
    report(isPlaying());
  }

  function leave() {
    report(false);
  }

  function stop() {
    clearInterval(timer);
    for (const e of EVENTS)
      document.removeEventListener(e, update, { capture: true });
    document.removeEventListener("visibilitychange", update);
    window.removeEventListener("pagehide", leave);
    window.removeEventListener("pageshow", update);
  }

  for (const e of EVENTS)
    document.addEventListener(e, update, { capture: true });
  document.addEventListener("visibilitychange", update);
  window.addEventListener("pagehide", leave);
  window.addEventListener("pageshow", update);
})();
