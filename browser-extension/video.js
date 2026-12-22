// @ts-check
// Content script (SPEC §4.2.1): tells the service worker whether a video is
// playing on this page while the page can be seen. Nothing about the page or
// the video is read or sent, only yes or no. A classic script: content
// scripts cannot be ES modules.
//
// The manifest runs it in new pages; the service worker also runs it in the
// pages already open when the extension starts (task 5.4.1), so it can run
// twice in one page: the newer copy takes over.
(() => {
  /** While a video plays it is checked, and reported again, this often. */
  const CHECK_MS = 5_000;
  /** Media events that can start or stop a video; they do not bubble. */
  const EVENTS = [
    "playing",
    "pause",
    "ended",
    "emptied",
    "loadeddata",
    "volumechange",
  ];
  /**
   * A silent video counts only when it is large: this share of the browser's
   * page area, or this many CSS pixels (about 854×480, for a player on a big
   * screen). Small ads and GIF loops stay out.
   */
  const LARGE_SHARE = 0.3;
  const LARGE_PX = 400_000;

  const scope = /** @type {{ activityTrackerVideoStop?: () => void }} */ (
    globalThis
  );
  scope.activityTrackerVideoStop?.();
  scope.activityTrackerVideoStop = stop;

  let reported = false;
  /** @type {ReturnType<typeof setInterval> | undefined} */
  let timer;

  /** @param {HTMLVideoElement} v */
  function isSilent(v) {
    // Chrome only: 0 while no sound was decoded (a video without a sound
    // track, as most GIF loops, need not be muted).
    const decoded = /** @type {{ webkitAudioDecodedByteCount?: number }} */ (v)
      .webkitAudioDecodedByteCount;
    return v.muted || v.volume === 0 || decoded === 0;
  }

  /** @param {HTMLVideoElement} v */
  function isLarge(v) {
    const { width, height } = v.getBoundingClientRect();
    const area = width * height;
    // In a frame the viewport is only the frame (a small ad fills its own),
    // so there the browser window is the measure.
    const viewport =
      window.top === window
        ? window.innerWidth * window.innerHeight
        : window.outerWidth * window.outerHeight;
    return area >= LARGE_PX || (area > 0 && area >= LARGE_SHARE * viewport);
  }

  /** The videos playing now, if the page can be seen. */
  function playingVideos() {
    // Hidden: a background tab, a minimized or a fully covered window.
    if (document.visibilityState !== "visible") return [];
    return [...document.querySelectorAll("video")].filter(
      (v) => !v.paused && !v.ended && v.readyState >= v.HAVE_CURRENT_DATA,
    );
  }

  /** @param {boolean} playing */
  function report(playing) {
    // A report while playing is repeated: the service worker forgets pages
    // that went silent (a crash) and may have been restarted.
    if (!playing && !reported) return;
    reported = playing;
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
    const videos = playingVideos();
    // Also for a small one that does not count: it may grow or get sound.
    clearInterval(timer);
    timer = videos.length > 0 ? setInterval(update, CHECK_MS) : undefined;
    report(videos.some((v) => !isSilent(v) || isLarge(v)));
  }

  function leave() {
    clearInterval(timer);
    report(false);
  }

  function stop() {
    clearInterval(timer);
    for (const e of EVENTS)
      document.removeEventListener(e, update, { capture: true });
    document.removeEventListener("visibilitychange", update);
    window.removeEventListener("pagehide", leave);
    window.removeEventListener("pageshow", update);
    try {
      chrome.runtime.onMessage.removeListener(onMessage);
    } catch {
      // The extension was reloaded: nothing calls it any more.
    }
  }

  /**
   * The service worker asks whether this script runs here (task 5.6.1). The
   * answer is that it is heard; what plays is reported again too.
   * @param {unknown} msg
   * @param {unknown} _sender
   * @param {(answer: boolean) => void} reply
   */
  function onMessage(msg, _sender, reply) {
    if (
      typeof msg !== "object" ||
      msg === null ||
      !("t" in msg) ||
      (msg.t !== "video_ping" && msg.t !== "video_stop")
    )
      return;
    if (msg.t === "video_stop") {
      // The Video module is off: nothing is watched until the service
      // worker runs a new copy.
      leave();
      stop();
      return;
    }
    reply(true);
    update();
  }

  for (const e of EVENTS)
    document.addEventListener(e, update, { capture: true });
  document.addEventListener("visibilitychange", update);
  window.addEventListener("pagehide", leave);
  window.addEventListener("pageshow", update);
  chrome.runtime.onMessage.addListener(onMessage);
  // A video may already play in a page that was open before.
  update();
})();
