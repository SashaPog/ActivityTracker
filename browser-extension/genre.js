// @ts-check
// Runs in YouTube's own world (SPEC §7.6): only there the player can be asked
// which video it holds and what category YouTube gives it.
(() => {
  const RETRIES = 5;
  const RETRY_MS = 1_000;

  function read() {
    const player = /** @type {{ getPlayerResponse?: () => any } | null} */ (
      /** @type {unknown} */ (document.getElementById("movie_player"))
    );
    const data = player?.getPlayerResponse?.();
    const videoId = data?.videoDetails?.videoId;
    const genre = data?.microformat?.playerMicroformatRenderer?.category;
    if (typeof videoId !== "string" || typeof genre !== "string") return false;
    window.postMessage(
      { activityTracker: "genre", videoId, genre },
      location.origin,
    );
    return true;
  }

  // The player gets its data a moment after the page says it has moved.
  function report(left = RETRIES) {
    if (!read() && left > 0) setTimeout(report, RETRY_MS, left - 1);
  }

  document.addEventListener("yt-navigate-finish", () => report());
  document.addEventListener("loadeddata", () => report(), { capture: true });
  report();
})();
